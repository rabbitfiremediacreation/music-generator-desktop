//! Start, verify and stop the one service process the app owns.
use super::{
    adapter::{self, Adapter},
    api::{Client, Info},
    environment,
    layout::Layout,
    package,
    precision::DitPrecision,
    release,
};
use crate::{
    engine::process::{self, OwnedProcess},
    error::{message, Error, Result},
};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

mod log;

const PORT_ATTEMPTS: u32 = 3;
const ANSWER_TIMEOUT: Duration = Duration::from_secs(60);
const READY_TIMEOUT: Duration = Duration::from_secs(15 * 60);
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(250);

/// Which program answers as the service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Engine {
    /// The publisher's Python service.
    Official,
    /// The app's own engine plug-in, which answers the same requests.
    Native,
}

impl Engine {
    /// The engine a stored song names as its runtime.
    pub fn of_runtime(name: &str) -> Self {
        match name {
            NATIVE_NAME => Self::Native,
            _ => Self::Official,
        }
    }

    /// Name the service has to answer with before any song text is sent.
    pub fn name(self) -> &'static str {
        match self {
            Self::Official => "acemusic",
            Self::Native => NATIVE_NAME,
        }
    }

    /// Each engine keeps its songs in a folder of its own: their formats differ.
    pub fn sessions(self, layout: &Layout) -> PathBuf {
        match self {
            Self::Official => layout.sessions(),
            Self::Native => layout.native_sessions(),
        }
    }

    fn log(self) -> &'static str {
        match self {
            Self::Official => "flash.log",
            Self::Native => "flash-mlx.log",
        }
    }
}

const NATIVE_NAME: &str = "flash-mlx";

/// Everything that decides whether a running service can be reused.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Launch {
    pub engine: Engine,
    pub program: PathBuf,
    pub models: PathBuf,
    /// Version the service has to report.
    pub version: String,
    /// Precision switch of the selected variant, for the language model and the text encoders.
    pub precision: Vec<String>,
    /// The user's model folder, which also holds the files of other models and LoRAs.
    models_dir: PathBuf,
    /// Python of the publisher's engine package; without it the service uses its own setup.
    python: Option<PathBuf>,
    /// Loaded into the language model at the start, so another one needs another service.
    lora: Option<Adapter>,
    pub dit_precision: DitPrecision,
    low_vram: bool,
}

impl Launch {
    pub fn new(layout: &Layout, models_dir: &Path, variant: &str) -> Result<Self> {
        let precision = match variant.strip_prefix("ace-music-flash-") {
            Some("mlx-4bit") => ["--bits", "4"],
            Some("mlx-8bit") => ["--bits", "8"],
            Some("int4") => ["--precision", "int4"],
            Some("int8") => ["--precision", "int8"],
            Some("bf16") => ["--precision", "bf16"],
            _ => return Err(message("Unknown model profile")),
        };
        let launch = Self {
            engine: Engine::Official,
            program: layout.service(),
            models: models_dir.join(release::MODEL_FOLDER),
            version: release::VERSION.into(),
            precision: precision.map(str::to_owned).into(),
            models_dir: models_dir.into(),
            python: None,
            lora: None,
            dit_precision: DitPrecision::default(),
            low_vram: false,
        };
        Ok(match package::folder(layout.data()) {
            Some(folder) => launch.packaged(&folder),
            None => launch,
        })
    }

    /// The same service from the engine package in `folder`.
    fn packaged(self, folder: &Path) -> Self {
        Self {
            program: package::service(folder),
            python: Some(package::python(folder)),
            ..self
        }
    }

    /// The app's own engine at `program`, in the version its catalog entry names.
    pub fn native(program: &Path, version: &str, models_dir: &Path, variant: &str) -> Result<Self> {
        let bits = match variant {
            "ace-music-flash-native-4bit" => "4",
            "ace-music-flash-native-8bit" => "8",
            _ => return Err(message("Unknown model profile")),
        };
        Ok(Self {
            engine: Engine::Native,
            program: crate::mlx_build::native_program(program),
            models: models_dir.join(release::MODEL_FOLDER),
            version: version.into(),
            precision: vec!["--bits".into(), bits.into()],
            models_dir: models_dir.into(),
            python: None,
            lora: None,
            dit_precision: DitPrecision::default(),
            low_vram: false,
        })
    }

    pub fn with_lora(self, lora: Option<Adapter>) -> Self {
        Self { lora, ..self }
    }

    /// What the user chose for the app's own engine.
    pub fn with_engine_settings(self, dit_precision: DitPrecision, low_vram: bool) -> Self {
        Self {
            dit_precision,
            low_vram,
            ..self
        }
    }

    /// The switches for everything that differs from the defaults. An engine package from before
    /// they existed does not know them and still runs with the defaults.
    fn engine_settings(&self) -> Vec<String> {
        let mut arguments = Vec::new();
        if self.dit_precision != DitPrecision::default() {
            arguments.extend(["--dit-precision", self.dit_precision.name()].map(str::to_owned));
        }
        if self.low_vram {
            arguments.extend(["--low-vram", "true"].map(str::to_owned));
        }
        arguments
    }

    /// A service that ends or fails while it starts. A LoRA or a changed engine setting is the
    /// likely reason.
    fn failure(&self) -> Error {
        message(match self.lora {
            Some(_) => "flash_lora_failed",
            None if !self.engine_settings().is_empty() => "flash_engine_settings_failed",
            None => "flash_start_failed",
        })
    }

    /// Whether a ready service computes what was asked for.
    fn ensure_applied(&self, info: &Info) -> Result<()> {
        adapter::ensure_applied(self.lora.as_ref(), info.lora.as_ref())?;
        let same_precision = info.dit_precision.unwrap_or_default() == self.dit_precision;
        let same_memory = info.low_vram.unwrap_or_default() == self.low_vram;
        (same_precision && same_memory)
            .then_some(())
            .ok_or_else(|| message("flash_engine_settings_failed"))
    }

    /// Folder the sandbox of an engine package has to open; the publisher's own setup has none.
    fn sandboxed_folder(&self) -> Option<&Path> {
        let packaged = self.engine == Engine::Native || self.python.is_some();
        packaged.then_some(self.models_dir.as_path())
    }

    fn arguments(&self, sessions: &Path, port: u16) -> Vec<String> {
        let path = |path: &Path| path.to_string_lossy().into_owned();
        let mut arguments = vec![
            "serve".into(),
            "--models".into(),
            path(&self.models),
            "--out".into(),
            path(sessions),
            "--port".into(),
            port.to_string(),
        ];
        if self.engine == Engine::Official {
            arguments.extend(["--model".into(), "flash".into()]);
        }
        arguments.extend(self.precision.iter().cloned());
        arguments.extend(self.lora.iter().flat_map(Adapter::arguments));
        arguments.extend(self.engine_settings());
        arguments
    }

    fn start(&self, layout: &Layout, port: u16) -> Result<OwnedProcess> {
        let log = layout.log(self.engine.log());
        if let Some(folder) = log.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let arguments = self.arguments(&self.engine.sessions(layout), port);
        match self.engine {
            Engine::Official => {
                let host = process::supervisor()?;
                let access = process::model_access(self.sandboxed_folder())?;
                let configure = |command: &mut Command| {
                    environment::for_service(command, layout);
                    command.envs(access).stderr(Stdio::piped());
                    if let Some(python) = &self.python {
                        environment::for_package(command, &host, python);
                    }
                };
                let mut process =
                    OwnedProcess::spawn_configured(&self.program, &arguments, &log, configure)?;
                log::follow(&mut process, &log, &self.models_dir)?;
                Ok(process)
            }
            Engine::Native => OwnedProcess::spawn_with_model_folder(
                &self.program,
                &arguments,
                &[],
                &log,
                self.sandboxed_folder(),
            ),
        }
    }
}

struct Running {
    launch: Launch,
    process: OwnedProcess,
    client: Client,
    port: u16,
    /// Only a service proven to be our own may be asked to shut down.
    verified: bool,
}

impl Running {
    fn spawn(layout: &Layout, launch: &Launch) -> Result<Self> {
        for folder in [
            launch.engine.sessions(layout),
            layout.config(),
            layout.cache(),
            layout.work(),
        ] {
            std::fs::create_dir_all(folder)?;
        }
        let port = free_port()?;
        let process = launch.start(layout, port)?;
        Ok(Self {
            launch: launch.clone(),
            process,
            client: Client::new(port)?,
            port,
            verified: false,
        })
    }

    fn alive(&mut self) -> bool {
        self.process.alive().unwrap_or(false)
    }

    /// Prove that the answer comes from the process started here before any song text is sent.
    async fn verify(&mut self, layout: &Layout) -> Result<Ownership> {
        let Ok(identity) = self.client.identity().await else {
            return Ok(Ownership::Silent);
        };
        if identity.service != self.launch.engine.name() {
            return Ok(Ownership::Foreign);
        }
        let launched = self.client.launched().await?;
        if !same_path(&launched.out, &self.launch.engine.sessions(layout))
            || !same_path(&launched.models, &self.launch.models)
            || !self.alive()
        {
            return Ok(Ownership::Foreign);
        }
        self.verified = true;
        if identity.version != self.launch.version {
            return Err(message("flash_service_incompatible"));
        }
        Ok(Ownership::Own)
    }
}

#[derive(Debug, PartialEq)]
enum Ownership {
    Silent,
    Foreign,
    Own,
}

impl Drop for Running {
    /// Ask for a clean end first so a running song keeps its state; the supervisor then makes sure.
    fn drop(&mut self) {
        if !self.verified || !self.alive() || request_shutdown(self.port).is_err() {
            return;
        }
        let deadline = Instant::now() + SHUTDOWN_TIMEOUT;
        while self.alive() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// Blocking on purpose: the exit hook has no async runtime left to wait on.
fn request_shutdown(port: u16) -> std::io::Result<()> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_secs(1))?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    write!(
        stream,
        "POST /api/shutdown HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    )?;
    stream.read(&mut [0; 16]).map(|_| ())
}

fn free_port() -> Result<u16> {
    Ok(TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?
        .local_addr()?
        .port())
}

fn same_path(reported: &str, expected: &Path) -> bool {
    let reported = Path::new(reported);
    reported == expected
        || matches!(
            (reported.canonicalize(), expected.canonicalize()),
            (Ok(reported), Ok(expected)) if reported == expected
        )
}

async fn pause(cancel: &CancellationToken) -> Result<()> {
    tokio::select! {
        _ = cancel.cancelled() => Err(Error::Cancelled),
        _ = tokio::time::sleep(POLL) => Ok(()),
    }
}

#[derive(Default)]
pub(crate) struct Service {
    running: Mutex<Option<Running>>,
}

impl Service {
    pub fn is_running(&self) -> bool {
        self.running.lock().unwrap().is_some()
    }

    /// False once the process ended on its own, for example after a crash.
    pub fn is_alive(&self) -> bool {
        self.running
            .lock()
            .unwrap()
            .as_mut()
            .is_some_and(Running::alive)
    }

    pub fn stop(&self) {
        let running = self.running.lock().unwrap().take();
        drop(running);
    }

    /// End a service that is too busy to answer, without asking for a clean end first.
    pub fn abort(&self) {
        let mut running = self.running.lock().unwrap().take();
        if let Some(running) = &mut running {
            running.verified = false;
        }
    }

    /// End the service only if its program lies in `folder`, and report whether it did.
    pub fn stop_from(&self, folder: &Path) -> bool {
        let running = self
            .running
            .lock()
            .unwrap()
            .take_if(|running| running.launch.program.starts_with(folder));
        running.is_some()
    }

    fn reusable(&self, launch: &Launch) -> Option<Client> {
        let mut running = self.running.lock().unwrap();
        let current = running.as_mut()?;
        (current.launch == *launch && current.alive()).then(|| current.client.clone())
    }

    /// Return a ready, verified service. The caller holds the app's single operation permit.
    pub(super) async fn start(
        &self,
        layout: &Layout,
        launch: &Launch,
        cancel: &CancellationToken,
    ) -> Result<Client> {
        if let Some(client) = self.reusable(launch) {
            return Ok(client);
        }
        self.stop();
        let mut failure = message("flash_start_failed");
        for _ in 0..PORT_ATTEMPTS {
            let mut running = Running::spawn(layout, launch)?;
            match connect(&mut running, layout, cancel).await {
                Ok(()) => {
                    wait_ready(&mut running, cancel).await?;
                    let client = running.client.clone();
                    *self.running.lock().unwrap() = Some(running);
                    return Ok(client);
                }
                Err(Attempt::Final(error)) => return Err(error),
                // Another program took the port first. It is left alone.
                Err(Attempt::PortTaken) => failure = message("flash_port_taken"),
            }
        }
        Err(failure)
    }
}

enum Attempt {
    PortTaken,
    Final(Error),
}

impl From<Error> for Attempt {
    fn from(error: Error) -> Self {
        Self::Final(error)
    }
}

async fn connect(
    running: &mut Running,
    layout: &Layout,
    cancel: &CancellationToken,
) -> std::result::Result<(), Attempt> {
    let started = Instant::now();
    loop {
        match running.verify(layout).await? {
            Ownership::Own => return Ok(()),
            Ownership::Foreign => return Err(Attempt::PortTaken),
            Ownership::Silent if !running.alive() => return Err(running.launch.failure().into()),
            Ownership::Silent if started.elapsed() > ANSWER_TIMEOUT => {
                return Err(message("flash_start_timeout").into())
            }
            Ownership::Silent => pause(cancel).await?,
        }
    }
}

async fn wait_ready(running: &mut Running, cancel: &CancellationToken) -> Result<()> {
    let started = Instant::now();
    let mut woken = false;
    loop {
        let info = match running.client.info().await {
            Ok(info) => info,
            Err(_) if !running.alive() => return Err(running.launch.failure()),
            Err(error) => return Err(error),
        };
        match info.readiness.as_str() {
            "ready" => return running.launch.ensure_applied(&info),
            "failed" => return Err(running.launch.failure()),
            "cold" if !woken => {
                running.client.wake().await?;
                woken = true;
            }
            _ if started.elapsed() > READY_TIMEOUT => return Err(message("flash_start_timeout")),
            _ => {}
        }
        pause(cancel).await?;
    }
}

#[cfg(test)]
mod tests;
