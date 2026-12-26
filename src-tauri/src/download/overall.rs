//! One progress for all files that load at the same time.
use super::DownloadProgress;
use serde::Serialize;

/// What the interface shows. `file` names the current file; with several `files` their number counts.
#[derive(Clone, Serialize)]
pub(crate) struct Overall {
    file: String,
    files: usize,
    phase: &'static str,
    downloaded: u64,
    total: u64,
    bytes_per_second: u64,
}

struct File {
    latest: DownloadProgress,
    /// False for a file that was already there and only needs its check.
    loads: bool,
}

impl File {
    fn is(&self, phase: &str) -> bool {
        self.latest.phase == phase
    }

    fn is_checking(&self) -> bool {
        self.is("verifying") && self.latest.downloaded < self.latest.total
    }

    fn loaded(&self) -> u64 {
        if self.is("downloading") {
            self.latest.downloaded
        } else {
            self.latest.total
        }
    }

    fn checked(&self) -> u64 {
        if self.is("verifying") {
            self.latest.downloaded
        } else {
            self.latest.total
        }
    }
}

/// The files of one operation with their latest state.
#[derive(Default)]
pub(super) struct Files(Vec<File>);

impl Files {
    pub(super) fn track(&mut self, next: DownloadProgress) {
        let loads = next.phase == "downloading";
        let known = self.0.iter_mut().find(|file| file.latest.file == next.file);
        match known {
            Some(file) => {
                // An installation names no size, so the known one stays.
                let total = match next.total {
                    0 => file.latest.total,
                    total => total,
                };
                file.latest = DownloadProgress { total, ..next };
                file.loads |= loads;
            }
            None => self.0.push(File {
                latest: next,
                loads,
            }),
        }
    }
}

/// Add up the files of all operations. Loading comes first, then the checks, then the installation.
pub(super) fn overall<'a>(operations: impl Iterator<Item = &'a Files>) -> Option<Overall> {
    let files: Vec<&File> = operations.flat_map(|files| &files.0).collect();
    let any = |phase| files.iter().any(|file| file.is(phase));
    if any("downloading") {
        let loading: Vec<_> = files.iter().copied().filter(|file| file.loads).collect();
        return sum(&loading, "downloading", File::loaded);
    }
    if any("installing") && !files.iter().any(|file| file.is_checking()) {
        let installing = files.into_iter().find(|file| file.is("installing"))?;
        // An installation reports no size, so its bar stays open.
        return Some(Overall {
            downloaded: 0,
            total: 0,
            ..sum(&[installing], "installing", File::checked)?
        });
    }
    sum(&files, "verifying", File::checked)
}

fn sum(files: &[&File], phase: &'static str, completed: fn(&File) -> u64) -> Option<Overall> {
    Some(Overall {
        file: files.first()?.latest.file.clone(),
        files: files.len(),
        phase,
        downloaded: files.iter().map(|file| completed(file)).sum(),
        total: files.iter().map(|file| file.latest.total).sum(),
        bytes_per_second: files.iter().map(|file| file.latest.bytes_per_second).sum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(file: &str, phase: &'static str, downloaded: u64, total: u64) -> DownloadProgress {
        DownloadProgress {
            file: file.into(),
            phase,
            downloaded,
            total,
            bytes_per_second: if phase == "downloading" { 5 } else { 0 },
        }
    }

    fn files(reports: impl IntoIterator<Item = DownloadProgress>) -> Files {
        let mut files = Files::default();
        for report in reports {
            files.track(report);
        }
        files
    }

    fn state(operations: &[Files]) -> (&'static str, usize, u64, u64, u64) {
        let all = overall(operations.iter()).unwrap();
        let speed = all.bytes_per_second;
        (all.phase, all.files, all.downloaded, all.total, speed)
    }

    #[test]
    fn files_that_load_at_the_same_time_share_one_progress() {
        let first = files([
            report("lm", "downloading", 1, 40),
            report("vae", "downloading", 2, 10),
            report("lm", "downloading", 5, 40),
        ]);
        let second = files([report("lm", "downloading", 3, 50)]);
        assert_eq!(state(&[first, second]), ("downloading", 3, 10, 100, 15));
    }

    #[test]
    fn a_loaded_file_stays_complete_while_others_load() {
        let mut files = files([
            report("lm", "downloading", 1, 40),
            report("vae", "downloading", 9, 10),
            report("vae", "verifying", 3, 10),
            report("old", "verifying", 1, 9),
        ]);
        let expected = ("downloading", 2, 11, 50, 5);
        assert_eq!(state(std::slice::from_ref(&files)), expected);
        files.track(DownloadProgress::complete("vae", 10));
        assert_eq!(state(&[files]), expected);
    }

    #[test]
    fn checks_follow_the_downloads_and_the_installation_comes_last() {
        let mut files = files([
            report("lm", "downloading", 39, 40),
            report("vae", "downloading", 9, 10),
            DownloadProgress::complete("vae", 10),
            report("lm", "verifying", 4, 40),
        ]);
        assert_eq!(
            state(std::slice::from_ref(&files)),
            ("verifying", 2, 14, 50, 0)
        );
        files.track(DownloadProgress::complete("lm", 40));
        files.track(report("python", "installing", 0, 0));
        let all = overall([files].iter()).unwrap();
        assert_eq!(
            (all.file.as_str(), all.phase, all.total),
            ("python", "installing", 0)
        );
    }

    #[test]
    fn an_installed_engine_counts_as_complete_beside_the_models() {
        let mut files = files([
            report("lm", "downloading", 0, 40),
            report("engine", "downloading", 9, 10),
            report("engine", "installing", 0, 0),
        ]);
        assert_eq!(
            state(std::slice::from_ref(&files)),
            ("downloading", 2, 10, 50, 5)
        );
        files.track(DownloadProgress::complete("engine", 10));
        files.track(DownloadProgress::complete("lm", 40));
        assert_eq!(state(&[files]), ("verifying", 2, 50, 50, 0));
    }
}
