//! What the log of the publisher's setup says about a failure.
use crate::{
    error::{message, Error},
    redirection_guard,
};
use std::{io, path::Path};

pub(super) const NAME: &str = "flash-setup.log";

/// Windows' error for a file or folder name beyond its limit, `ERROR_FILENAME_EXCED_RANGE`.
const PATH_TOO_LONG: i32 = 206;

/// Name the reason of a failed setup where the log shows one the user can act on.
pub(super) fn explain(error: Error, log: &Path) -> Error {
    match error {
        Error::Cancelled => Error::Cancelled,
        _ if redirection_guard::reported_in(log) => message("flash_setup_redirected"),
        _ if cfg!(windows) && reports_long_path(log) => message("flash_path_too_long"),
        error => error,
    }
}

fn reports_long_path(log: &Path) -> bool {
    let log = std::fs::read(log).unwrap_or_default();
    let description = io::Error::from_raw_os_error(PATH_TOO_LONG).to_string();
    names_long_path(&String::from_utf8_lossy(&log), &description)
}

/// Some programs log the error's number, Python's build tools only its description in the
/// language of the system and without the final dot.
fn names_long_path(log: &str, description: &str) -> bool {
    let text = description.split(" (os error").next().unwrap_or_default();
    let text = text.trim_end_matches('.');
    [
        text,
        &format!("(os error {PATH_TOO_LONG})"),
        &format!("[WinError {PATH_TOO_LONG}]"),
    ]
    .iter()
    .any(|sign| !sign.is_empty() && log.contains(sign))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GERMAN: &str = "Der Dateiname oder die Erweiterung ist zu lang. (os error 206)";

    #[test]
    fn a_path_beyond_the_limit_is_recognized_in_any_language() {
        for line in [
            r"error: could not create 'build\wheel\.\acemusic': Der Dateiname oder die Erweiterung ist zu lang",
            "failed to create directory: File name too long (os error 206)",
            "OSError: [WinError 206] The filename or extension is too long",
        ] {
            let log = format!("Preparing Python 3.13\n{line}\n");
            assert!(names_long_path(&log, GERMAN), "{line}");
        }
        let other = "error: Failed to fetch: connection reset (os error 10054)";
        assert!(!names_long_path(other, GERMAN));
        assert!(!names_long_path(other, ""));
    }

    #[test]
    fn a_setup_stopped_by_redirection_guard_asks_for_a_restart() {
        let root = tempfile::tempdir().unwrap();
        let log = root.path().join(NAME);
        for (content, expected) in [
            ("error: no space left", "flash_setup_failed"),
            ("cause: … (os error 448)", "flash_setup_redirected"),
        ] {
            std::fs::write(&log, content).unwrap();
            let explained = explain(message("flash_setup_failed"), &log);
            assert_eq!(explained.to_string(), expected);
        }
        assert!(matches!(explain(Error::Cancelled, &log), Error::Cancelled));
    }

    #[cfg(windows)]
    #[test]
    fn the_description_comes_from_the_system() {
        let root = tempfile::tempdir().unwrap();
        let log = root.path().join(NAME);
        let description = io::Error::from_raw_os_error(PATH_TOO_LONG).to_string();
        let text = description.split(". (os error").next().unwrap();
        std::fs::write(&log, format!("error: could not create 'x': {text}")).unwrap();
        let explained = explain(message("flash_setup_failed"), &log);
        assert_eq!(explained.to_string(), "flash_path_too_long");
    }
}
