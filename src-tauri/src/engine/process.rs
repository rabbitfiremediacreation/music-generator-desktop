use crate::{
    error::{message, Result},
    work_folder,
};
use std::{
    io::Read,
    path::Path,
    process::{Child, ChildStderr, Command, Stdio},
    time::Duration,
};

#[cfg(target_os = "macos")]
mod plugin;

#[cfg(target_os = "macos")]
pub(crate) use plugin::ACE_PLUGIN;

/// Names the packaged Python plug-in. A service that starts Python itself can only start a
/// program of the signed app, so the helper then takes Python's command line.
pub(crate) const PYTHON_PLUGIN: &str = "MUSIC_PYTHON_PLUGIN";

/// The app's own program that hosts and supervises engines.
pub(crate) fn supervisor() -> std::io::Result<std::path::PathBuf> {
    #[cfg(test)]
    if let Some(test_binary) = std::env::var_os("MUSIC_ENGINE_QA_SUPERVISOR")
        .or_else(|| std::env::var_os("MUSIC_STEM_QA_SUPERVISOR"))
    {
        return Ok(test_binary.into());
    }
    let executable = std::env::current_exe()?;
    #[cfg(target_os = "macos")]
    {
        let helper = executable.with_file_name("music-engine-supervisor");
        if helper.is_file() {
            return Ok(helper);
        }
    }
    Ok(executable)
}

#[cfg(target_os = "macos")]
pub(crate) fn plugin_command(engine: &Path) -> std::io::Result<tokio::process::Command> {
    Ok(plugin::command(supervisor()?, engine, true).into())
}

pub(crate) fn probe_command(engine: &Path) -> std::io::Result<tokio::process::Command> {
    #[cfg(target_os = "macos")]
    if plugin::is_plugin(engine) {
        return Ok(plugin::command(supervisor()?, engine, false).into());
    }
    Ok(tokio::process::Command::new(engine))
}

/// Environment through which an engine in App Sandbox opens the user's model folder.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
pub(crate) fn model_access(folder: Option<&Path>) -> Result<Option<(&'static str, String)>> {
    #[cfg(target_os = "macos")]
    if let Some(folder) = folder {
        return Ok(Some((
            "MUSIC_MODEL_BOOKMARK",
            crate::sandbox::transfer(folder)?,
        )));
    }
    Ok(None)
}

pub struct OwnedProcess {
    child: Child,
}

impl OwnedProcess {
    pub fn spawn(engine: &Path, args: &[String], cpu: bool, log: &Path) -> Result<Self> {
        let models = args
            .iter()
            .position(|arg| arg == "--models" || arg == "--model")
            .and_then(|index| args.get(index + 1))
            .map(Path::new);
        let environment = if cpu {
            vec![("GGML_BACKEND", "CPU".to_owned())]
        } else {
            Vec::new()
        };
        Self::spawn_with_model_folder(engine, args, &environment, log, models)
    }

    pub fn spawn_with_model_folder(
        engine: &Path,
        args: &[String],
        environment: &[(&str, String)],
        log: &Path,
        model_folder: Option<&Path>,
    ) -> Result<Self> {
        let access = model_access(model_folder)?;
        Self::spawn_configured(engine, args, log, |command| {
            command.envs(access);
            command.envs(environment.iter().map(|(name, value)| (name, value)));
        })
    }

    /// Start below the supervisor after the caller adjusted environment and working directory.
    pub(crate) fn spawn_configured(
        engine: &Path,
        args: &[String],
        log: &Path,
        configure: impl FnOnce(&mut Command),
    ) -> Result<Self> {
        let stdout = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)?;
        #[cfg(target_os = "macos")]
        let mut command = {
            let executable = supervisor()?;
            if plugin::is_plugin(engine) {
                plugin::command(executable, engine, true)
            } else {
                supervisor_command(executable, engine)
            }
        };
        #[cfg(not(target_os = "macos"))]
        let mut command = supervisor_command(supervisor()?, engine);
        // All owned engines log under the app data root's logs/ directory.
        let root = log.parent().and_then(Path::parent);
        if let Some(root) = root {
            crate::cuda_runtime::configure_command(&mut command, root);
        }
        command
            .args(args)
            .current_dir(
                engine
                    .parent()
                    .ok_or_else(|| message("Invalid engine location"))?,
            )
            .stdin(Stdio::piped())
            .stdout(stdout.try_clone()?)
            .stderr(stdout);
        configure(&mut command);
        command.envs(root.map(work_folder::lock_variable));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        Ok(Self {
            child: command.spawn()?,
        })
    }
    #[cfg(all(test, unix))]
    pub(crate) fn from_child(child: Child) -> Self {
        Self { child }
    }
    /// The error output, if the caller of `spawn_configured` had it piped instead of logged.
    pub(crate) fn take_stderr(&mut self) -> Option<ChildStderr> {
        self.child.stderr.take()
    }
    pub fn alive(&mut self) -> Result<bool> {
        Ok(self.child.try_wait()?.is_none())
    }
    pub fn status(&mut self) -> Result<Option<std::process::ExitStatus>> {
        Ok(self.child.try_wait()?)
    }
}

fn supervisor_command(executable: std::path::PathBuf, engine: &Path) -> Command {
    let mut command = Command::new(executable);
    command.arg("--engine-supervisor").arg(engine);
    command
}

impl Drop for OwnedProcess {
    fn drop(&mut self) {
        // Closing the control pipe also stops the engine when the GUI crashes.
        drop(self.child.stdin.take());
        for _ in 0..60 {
            if self.child.try_wait().ok().flatten().is_some() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Run an engine until it ends or the app closes the control pipe.
///
/// The engine gets the empty lock file of the work folders as its input. On Unix the lock thus
/// lasts as long as the engine, even if this supervisor is killed first.
pub fn supervise() -> Option<i32> {
    #[cfg(target_os = "macos")]
    if let Some(code) = plugin::cli() {
        return Some(code);
    }
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--engine-supervisor")) {
        return None;
    }
    let Some(engine) = args.next() else {
        return Some(2);
    };
    let mut command = Command::new(engine);
    command
        .args(args)
        .stdin(work_folder::hold_for_engine().map_or_else(Stdio::null, Stdio::from));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            eprintln!("Engine launch: {e}");
            return Some(1);
        }
    };
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = std::io::stdin().read(&mut [0u8; 1]);
        let _ = send.send(());
    });
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            if status.code().is_none() {
                eprintln!("Engine exited: {status}");
            }
            return Some(status.code().unwrap_or(1));
        }
        if receive.recv_timeout(Duration::from_millis(100)).is_ok() {
            let _ = child.kill();
            let _ = child.wait();
            return Some(0);
        }
    }
}
