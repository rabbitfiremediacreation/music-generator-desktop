//! Windows Installer runs under "Redirection Guard", and every program it starts inherits it.
//! Such a process must not follow links that a normal user created, as `uv` does for its Python.
//! The guard cannot be switched off from inside, only a start through the desktop is free of it.
#[cfg(windows)]
mod desktop_shell;

use std::path::Path;

/// First argument of the process that the desktop started in place of a guarded one.
#[cfg(any(windows, test))]
const RESTARTED: &str = "--restarted-by-desktop";

/// Hand a guarded start over to the desktop shell. `true` means that this process should end.
/// Development builds stay attached to their terminal, whose environment a restart would lose.
#[cfg(windows)]
pub fn restarted() -> bool {
    let first = std::env::args_os().nth(1);
    if cfg!(debug_assertions) || !needs_restart(desktop_shell::guarded(), first.as_deref()) {
        return false;
    }
    match desktop_shell::restart() {
        Ok(()) => true,
        Err(error) => {
            eprintln!("Unable to restart without Redirection Guard: {error}");
            false
        }
    }
}

/// Only a guarded process restarts, and the one it started never does so again.
#[cfg(any(windows, test))]
fn needs_restart(guarded: bool, first_argument: Option<&std::ffi::OsStr>) -> bool {
    guarded && first_argument.is_none_or(|argument| argument != RESTARTED)
}

/// Put the mark first, so that no quoting in the untouched original arguments can hide it.
#[cfg(any(windows, test))]
fn restart_arguments(original: &str) -> String {
    format!("{RESTARTED} {original}")
}

/// Whether a program reported in `log` that the guard kept it from following a link.
/// The code stays the same in every display language of Windows.
pub(crate) fn reported_in(log: &Path) -> bool {
    std::fs::read(log).is_ok_and(|bytes| String::from_utf8_lossy(&bytes).contains("(os error 448)"))
}

#[cfg(test)]
mod tests;
