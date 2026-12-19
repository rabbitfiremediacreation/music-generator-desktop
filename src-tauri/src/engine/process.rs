use crate::error::{message, Result};
use std::{
    io::Read,
    path::Path,
    process::{Child, Command, Stdio},
    time::Duration,
};

#[cfg(target_os = "macos")]
mod plugin;

#[cfg(target_os = "macos")]
pub(crate) use plugin::ACE_PLUGIN;

fn supervisor() -> std::io::Result<std::path::PathBuf> {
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
        #[cfg_attr(not(target_os = "macos"), allow(unused_variables))] model_folder: Option<&Path>,
    ) -> Result<Self> {
        #[cfg(target_os = "macos")]
        let bookmark = model_folder.map(crate::sandbox::transfer).transpose()?;
        Self::spawn_configured(engine, args, log, |command| {
            #[cfg(target_os = "macos")]
            if let Some(bookmark) = bookmark {
                command.env("MUSIC_MODEL_BOOKMARK", bookmark);
            }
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
        if let Some(root) = log.parent().and_then(Path::parent) {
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
    command.args(args).stdin(Stdio::null());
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
