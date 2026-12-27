//! Read-only access to the log files of the app.
use super::Redactor;
use crate::error::{message, Result};
use serde::Serialize;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

/// How much of the end of a file is searched.
const SEARCHED_BYTES: u64 = 1024 * 1024;
const LINE_CHARACTERS: usize = 2000;
pub(crate) const MAX_LINES: usize = 400;

#[derive(Debug, Serialize)]
pub(crate) struct LogFile {
    pub name: String,
    pub bytes: u64,
    /// When the file was last written, in UTC.
    pub modified: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Excerpt {
    pub name: String,
    pub text: String,
    /// Whether the file has earlier or longer lines that are missing here.
    pub shortened: bool,
}

/// The end of a file.
pub(crate) struct End {
    /// Whole lines, up to the last one as far as it is written.
    pub lines: Vec<u8>,
    /// Whether the file has earlier lines.
    pub shortened: bool,
}

/// The logs and test reports in the log folder, last written first. Links are left out. The size is
/// asked for each file, because Windows lists outdated ones while an engine writes.
pub(crate) fn list(root: &Path) -> Vec<LogFile> {
    let Ok(entries) = std::fs::read_dir(root.join("logs")) else {
        return Vec::new();
    };
    let mut files: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let metadata = entry.path().symlink_metadata().ok()?;
            let readable = name.ends_with(".log") || name.ends_with("-report.json");
            (readable && metadata.is_file()).then(|| LogFile {
                name,
                bytes: metadata.len(),
                modified: metadata
                    .modified()
                    .ok()
                    .map(|time| chrono::DateTime::<chrono::Utc>::from(time).to_rfc3339()),
            })
        })
        .collect();
    files.sort_by(|a, b| b.modified.cmp(&a.modified));
    files
}

/// The last whole lines of a file within `limit` bytes. Unless the file is read from its beginning,
/// the first line is cut off and left out.
pub(crate) fn end(file: &Path, limit: u64) -> std::io::Result<End> {
    let mut file = File::open(file)?;
    let start = file.metadata()?.len().saturating_sub(limit);
    file.seek(SeekFrom::Start(start))?;
    let mut lines = Vec::new();
    file.take(limit).read_to_end(&mut lines)?;
    if start > 0 {
        let cut = lines.iter().position(|byte| *byte == b'\n');
        lines.drain(..cut.map_or(lines.len(), |line_end| line_end + 1));
    }
    Ok(End {
        lines,
        shortened: start > 0,
    })
}

/// The last lines of a listed file, optionally only those that contain `search` in any case.
pub(crate) fn tail(
    root: &Path,
    name: &str,
    lines: usize,
    search: Option<&str>,
    redactor: &Redactor,
) -> Result<Excerpt> {
    // Only listed names are opened, so a name can never lead out of the folder.
    if !list(root).iter().any(|file| file.name == name) {
        return Err(message("debug_log_unknown"));
    }
    let end = end(&root.join("logs").join(name), SEARCHED_BYTES)?;
    let content = String::from_utf8_lossy(&end.lines);
    let search = search.map(str::to_lowercase);
    let matching: Vec<_> = content
        .lines()
        .filter(|line| match &search {
            Some(search) => line.to_lowercase().contains(search),
            None => true,
        })
        .collect();
    let first = matching.len().saturating_sub(lines.min(MAX_LINES));
    let mut shortened = end.shortened || first > 0;
    let mut text = String::new();
    for line in &matching[first..] {
        // Hide before cutting, because half a path or key would no longer be recognized.
        let line = redactor.apply(line);
        match line.char_indices().nth(LINE_CHARACTERS) {
            Some((end, _)) => {
                shortened = true;
                text.push_str(&line[..end]);
                text.push('…');
            }
            None => text.push_str(&line),
        }
        text.push('\n');
    }
    Ok(Excerpt {
        name: name.into(),
        text,
        shortened,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("logs")).unwrap();
        root
    }

    fn read(root: &Path, name: &str, lines: usize, search: Option<&str>) -> Result<Excerpt> {
        tail(root, name, lines, search, &Redactor::new(root, None))
    }

    #[test]
    fn only_logs_of_the_app_are_listed_and_opened() {
        let root = folder();
        for name in [
            "logs/desktop.log",
            "logs/labs-report.json",
            "logs/notes.txt",
            "secret.log",
        ] {
            std::fs::write(root.path().join(name), "content").unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(
            root.path().join("secret.log"),
            root.path().join("logs/link.log"),
        )
        .unwrap();
        let mut names: Vec<_> = list(root.path())
            .into_iter()
            .map(|file| file.name)
            .collect();
        names.sort();
        assert_eq!(names, ["desktop.log", "labs-report.json"]);
        for name in ["../secret.log", "notes.txt", "link.log", "", "/etc/passwd"] {
            assert!(read(root.path(), name, 10, None).is_err(), "{name}");
        }
        assert!(list(&root.path().join("missing")).is_empty());
    }

    #[test]
    fn the_end_of_a_log_is_read_without_paths() {
        let root = folder();
        let log = root.path().join("logs/engine.log");
        let path = root.path().display().to_string();
        std::fs::write(&log, format!("one\nERROR in {path}/x\nthree\n")).unwrap();
        let excerpt = read(root.path(), "engine.log", 2, None).unwrap();
        assert_eq!(excerpt.text, "ERROR in [app data]/x\nthree\n");
        assert!(excerpt.shortened);
        let found = read(root.path(), "engine.log", 10, Some("error")).unwrap();
        assert_eq!(found.text, "ERROR in [app data]/x\n");
        assert!(!found.shortened);
    }

    #[test]
    fn large_logs_start_with_a_whole_line_and_long_lines_are_cut() {
        let root = folder();
        let mut content = "ä".repeat(SEARCHED_BYTES as usize);
        content.push_str("\nlast\n");
        std::fs::write(root.path().join("logs/engine.log"), &content).unwrap();
        let excerpt = read(root.path(), "engine.log", 10, None).unwrap();
        assert_eq!((excerpt.text.as_str(), excerpt.shortened), ("last\n", true));
        std::fs::write(root.path().join("logs/engine.log"), "x".repeat(3000)).unwrap();
        let excerpt = read(root.path(), "engine.log", 10, None).unwrap();
        assert_eq!(excerpt.text.chars().count(), LINE_CHARACTERS + 2);
        assert!(excerpt.shortened);
    }
}
