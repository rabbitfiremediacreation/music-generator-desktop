//! Sends progress to the interface only as often as a user can follow it.
use super::ImportProgress;
use std::{
    cell::Cell,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Runtime};

const INTERVAL: Duration = Duration::from_millis(200);

/// Send the progress of an import or a folder move to the interface as `event`.
pub(crate) fn events<R: Runtime>(
    app: &AppHandle<R>,
    event: &'static str,
) -> impl Fn(ImportProgress) + Send + 'static {
    let app = app.clone();
    throttled(move |progress| {
        let _ = app.emit(event, progress);
    })
}

/// Pass on one update per interval and every change of the phase. The last phase, `committing`,
/// carries the complete counts, so the final state always arrives.
pub(crate) fn throttled(report: impl Fn(ImportProgress)) -> impl Fn(ImportProgress) {
    throttled_by(Instant::now, report)
}

fn throttled_by(
    now: impl Fn() -> Instant,
    report: impl Fn(ImportProgress),
) -> impl Fn(ImportProgress) {
    let last = Cell::new(None);
    move |progress| {
        let now = now();
        let waiting = last
            .get()
            .is_some_and(|(phase, sent)| phase == progress.phase && now - sent < INTERVAL);
        if !waiting {
            last.set(Some((progress.phase, now)));
            report(progress);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Report each update after the given milliseconds and return what passed as phase, bytes and files.
    fn passed(updates: &[(u64, &'static str, u64, usize)]) -> Vec<(&'static str, u64, usize)> {
        let clock = Cell::new(Instant::now());
        let seen = RefCell::new(Vec::new());
        let report = throttled_by(
            || clock.get(),
            |progress| {
                seen.borrow_mut()
                    .push((progress.phase, progress.copied_bytes, progress.files))
            },
        );
        for &(milliseconds, phase, copied_bytes, files) in updates {
            clock.set(clock.get() + Duration::from_millis(milliseconds));
            report(ImportProgress {
                phase,
                copied_bytes,
                total_bytes: 100,
                files,
                total_files: 100,
            });
        }
        drop(report);
        seen.into_inner()
    }

    #[test]
    fn one_large_file_is_reported_once_per_interval() {
        assert_eq!(
            passed(&[
                (0, "copying", 0, 0),
                (199, "copying", 1, 0),
                (1, "copying", 2, 0),
                (100, "copying", 3, 0),
                (100, "copying", 4, 0),
            ]),
            [("copying", 0, 0), ("copying", 2, 0), ("copying", 4, 0)]
        );
    }

    #[test]
    fn many_small_files_send_at_most_five_updates_per_second() {
        let updates: Vec<_> = (0..1000)
            .map(|file| (1, "copying", file as u64, file))
            .collect();
        assert_eq!(passed(&updates).len(), 5);
    }

    #[test]
    fn a_new_phase_and_with_it_the_final_state_arrives_at_once() {
        assert_eq!(
            passed(&[
                (0, "checking", 0, 0),
                (0, "copying", 0, 0),
                (0, "copying", 100, 100),
                (0, "committing", 100, 100),
            ]),
            [
                ("checking", 0, 0),
                ("copying", 0, 0),
                ("committing", 100, 100)
            ]
        );
    }
}
