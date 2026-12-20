use super::*;
use std::ffi::OsStr;

#[test]
fn only_the_first_guarded_start_is_handed_over() {
    for (guarded, first_argument, expected) in [
        (true, None, true),
        (true, Some("song.wav"), true),
        (true, Some(RESTARTED), false),
        (false, None, false),
        (false, Some("song.wav"), false),
        (false, Some(RESTARTED), false),
    ] {
        assert_eq!(
            needs_restart(guarded, first_argument.map(OsStr::new)),
            expected,
            "{guarded} {first_argument:?}"
        );
    }
}

#[test]
fn the_mark_comes_first_and_the_original_arguments_stay_untouched() {
    for original in ["", r#""C:\My Songs\" --flag "a ""b"" c""#, r#""unclosed"#] {
        let arguments = restart_arguments(original);
        assert_eq!(arguments.split(' ').next(), Some(RESTARTED));
        assert!(arguments.ends_with(original));
    }
}

#[test]
fn a_blocked_link_is_recognized_by_its_code_in_every_language() {
    let folder = tempfile::tempdir().unwrap();
    let log = folder.path().join("setup.log");
    assert!(!reported_in(&log));
    for (text, expected) in [
        (
            "Der Pfad enthält einen nicht vertrauenswürdigen Bereitstellungspunkt. (os error 448)",
            true,
        ),
        (
            "The path contains an untrusted mount point. (os error 448)\nerror: stopped",
            true,
        ),
        ("Access is denied. (os error 5)", false),
        ("Downloaded 448 files", false),
    ] {
        std::fs::write(&log, text).unwrap();
        assert_eq!(reported_in(&log), expected, "{text}");
    }
    std::fs::write(&log, b"\xff\xfe (os error 448)").unwrap();
    assert!(reported_in(&log));
}
