//! Puts crashes of the app's own code into the log.
use std::{
    fs::File,
    io::Write,
    panic::{self, PanicHookInfo},
};

/// Add every panic to `log` and pass it on to the hook that was set before. The hook writes through
/// its own handle, because the panicking thread may hold the locks of the other writers.
pub(super) fn record(log: File) {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = (&log).write_all(entry(info).as_bytes());
        previous(info);
    }));
}

/// One line with the place and the message.
fn entry(info: &PanicHookInfo) -> String {
    format!(
        "{} ERROR Panic pid={} thread={:?} {:?}\n",
        chrono::Utc::now().to_rfc3339(),
        std::process::id(),
        std::thread::current().name().unwrap_or("unnamed"),
        info.to_string(),
    )
}

#[cfg(test)]
mod tests {
    use crate::startup::Startup;
    use std::{panic, process::Command, time::Instant};

    const ROOT: &str = "MUSIC_PANIC_TEST_ROOT";

    /// The hook belongs to the whole process, so this runs in one of its own.
    #[test]
    #[ignore = "subprocess fixture for the panic hook"]
    fn panic_fixture() {
        let root = std::env::var_os(ROOT).unwrap();
        panic::set_hook(Box::new(|_| eprintln!("previous hook called")));
        let startup = Startup::new(root.clone().into(), root.into(), Instant::now());
        startup.initialize_logging().unwrap();
        let _log = startup.log.lock().unwrap();
        panic!("broken\nin two lines");
    }

    #[test]
    fn a_panic_is_logged_with_place_and_message_even_while_the_log_is_locked() {
        let root = tempfile::tempdir().unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "--nocapture"])
            .arg("startup::logging::panics::tests::panic_fixture")
            .env(ROOT, root.path())
            .output()
            .unwrap();
        assert!(!output.status.success());
        let printed = String::from_utf8_lossy(&output.stderr);
        assert!(printed.contains("previous hook called"), "{printed}");
        let log = std::fs::read_to_string(root.path().join("logs/desktop.log")).unwrap();
        let line = log.lines().find(|line| line.contains("Panic")).unwrap();
        assert!(line.contains("panics.rs:"), "{line}");
        assert!(line.contains(r"broken\nin two lines"), "{line}");
    }
}
