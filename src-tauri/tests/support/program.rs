use std::{path::Path, process::Command};

/// Write an executable shell script that a test can start at once.
///
/// A child process does the writing. If the test process held the file open for writing, a program
/// started by a parallel test could briefly inherit that handle, and Linux would then refuse to
/// start the script with "Text file busy". Renaming the finished file does not prevent this.
pub fn write_program(path: &Path, script: &str) {
    let status = Command::new("/bin/sh")
        .args(["-c", r#"printf %s "$2" > "$1" && chmod 755 "$1""#, "sh"])
        .arg(path)
        .arg(script)
        .status()
        .unwrap();
    assert!(status.success(), "{} was not written", path.display());
}
