//! Keeps the log folder within a fixed size, whatever the app and its engines write.
use crate::problem_report::logs;
use std::{
    cmp::Reverse,
    fs::File,
    io::{Result, Write},
    path::{Path, PathBuf},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

/// What all logs together keep when the app starts. The rest up to `WHILE_RUNNING` is room for the
/// session, so that logs are rarely shortened while an engine writes them.
pub(super) const AT_START: u64 = 16 * 1024 * 1024;
const WHILE_RUNNING: u64 = 32 * 1024 * 1024;
const INTERVAL: Duration = Duration::from_secs(10);

/// Hold the limit until the app ends.
pub(in crate::startup) async fn watch(root: PathBuf, stop: CancellationToken) {
    while stop
        .run_until_cancelled(tokio::time::sleep(INTERVAL))
        .await
        .is_some()
    {
        let root = root.clone();
        let _ = tokio::task::spawn_blocking(move || enforce(&root, WHILE_RUNNING)).await;
    }
}

/// Shorten the largest logs until the whole folder fits into `limit`. Test reports count but stay
/// complete: each is a small file that the next run replaces.
pub(super) fn enforce(root: &Path, limit: u64) {
    let mut files = logs::list(root);
    let mut total: u64 = files.iter().map(|file| file.bytes).sum();
    files.retain(|file| file.name.ends_with(".log"));
    files.sort_by_key(|file| Reverse(file.bytes));
    let share = limit / 2 / files.len().max(1) as u64;
    for file in files {
        if total <= limit || file.bytes <= share {
            break;
        }
        match shorten(&root.join("logs").join(&file.name), share) {
            Ok(()) => total -= file.bytes - share,
            Err(error) => tracing::warn!(name = file.name, %error, "Could not shorten a log"),
        }
    }
}

/// Keep the last whole lines within `bytes`. The file stays the same one, because running engines
/// hold it open for appending and training locks it. They continue at its new end, and the kept
/// lines are appended as well in case an engine writes to the emptied file first.
fn shorten(file: &Path, bytes: u64) -> Result<()> {
    let end = logs::end(file, bytes)?;
    File::options().write(true).truncate(true).open(file)?;
    File::options()
        .append(true)
        .open(file)?
        .write_all(&end.lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::startup::Startup;
    use std::time::Instant;

    const LIMIT: u64 = 4000;

    fn folder() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("logs")).unwrap();
        root
    }

    fn write(root: &Path, name: &str, lines: usize) {
        let content: String = (0..lines).map(|line| format!("line {line:04}\n")).collect();
        std::fs::write(root.join("logs").join(name), content).unwrap();
    }

    fn read(root: &Path, name: &str) -> String {
        std::fs::read_to_string(root.join("logs").join(name)).unwrap()
    }

    fn total(root: &Path) -> u64 {
        logs::list(root).iter().map(|file| file.bytes).sum()
    }

    #[test]
    fn the_largest_log_keeps_its_last_whole_lines() {
        let root = folder();
        write(root.path(), "engine.log", 1000);
        write(root.path(), "desktop.log", 20);
        let small = read(root.path(), "desktop.log");
        enforce(root.path(), LIMIT);
        let log = read(root.path(), "engine.log");
        assert!(log.starts_with("line ") && log.ends_with("line 0999\n"));
        assert!((900..=1000).contains(&log.len()), "{}", log.len());
        assert_eq!(read(root.path(), "desktop.log"), small);
    }

    #[test]
    fn any_number_of_logs_fits_into_the_limit() {
        let root = folder();
        for number in 0..30 {
            write(root.path(), &format!("engine-{number}.log"), 40);
        }
        enforce(root.path(), LIMIT);
        assert!(total(root.path()) <= LIMIT);
        assert!(total(root.path()) > 0);
    }

    #[test]
    fn logs_within_the_limit_stay_as_they_are() {
        let root = folder();
        write(root.path(), "engine.log", 400);
        enforce(root.path(), LIMIT);
        assert_eq!(total(root.path()), 4000);
    }

    #[test]
    fn a_running_engine_continues_at_the_new_end() {
        let root = folder();
        write(root.path(), "engine.log", 1000);
        let mut engine = File::options()
            .append(true)
            .open(root.path().join("logs/engine.log"))
            .unwrap();
        engine.write_all(b"before\n").unwrap();
        enforce(root.path(), LIMIT);
        engine.write_all(b"after\n").unwrap();
        let log = read(root.path(), "engine.log");
        assert!(log.ends_with("line 0999\nbefore\nafter\n"), "{log}");
        assert!(log.len() as u64 <= LIMIT);
    }

    #[test]
    fn a_test_report_stays_complete_and_other_files_untouched() {
        let root = folder();
        write(root.path(), "labs-report.json", 600);
        write(root.path(), "notes.txt", 600);
        write(root.path(), "engine.log", 1000);
        enforce(root.path(), LIMIT);
        assert_eq!(read(root.path(), "labs-report.json").len(), 6000);
        assert_eq!(read(root.path(), "notes.txt").len(), 6000);
        assert!(read(root.path(), "engine.log").len() <= 2000);
    }

    #[test]
    fn a_start_makes_room_for_the_session() {
        let root = folder();
        write(root.path(), "engine.log", 2 * AT_START as usize / 10);
        Startup::new(root.path().into(), root.path().into(), Instant::now())
            .initialize_logging()
            .unwrap();
        assert!(total(root.path()) <= AT_START);
        assert!(read(root.path(), "engine.log").ends_with("\n"));
    }

    #[tokio::test(start_paused = true)]
    async fn a_long_session_is_checked_until_the_app_ends() {
        let root = folder();
        let log = root.path().join("logs/engine.log");
        let stop = CancellationToken::new();
        let watch = tokio::spawn(watch(root.path().into(), stop.clone()));
        for _ in 0..2 {
            File::create(&log)
                .unwrap()
                .set_len(WHILE_RUNNING + 1)
                .unwrap();
            tokio::time::sleep(INTERVAL * 2).await;
            assert!(total(root.path()) <= WHILE_RUNNING);
        }
        stop.cancel();
        watch.await.unwrap();
    }
}
