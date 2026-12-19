//! The publisher's service prints where it loads its models from, whatever its log level is.
use crate::{engine::process::OwnedProcess, error::Result};
use std::{
    cmp::Reverse,
    fs::OpenOptions,
    io::{BufRead, BufReader, Read, Write},
    path::Path,
};

const MODELS: &str = "<models>";

/// Write what the service prints to `log`, with the user's model folder left out.
/// Its error output must be piped.
pub(super) fn follow(process: &mut OwnedProcess, log: &Path, models_dir: &Path) -> Result<()> {
    let Some(output) = process.take_stderr() else {
        return Ok(());
    };
    let log = OpenOptions::new().create(true).append(true).open(log)?;
    let folders = spellings(models_dir);
    std::thread::spawn(move || copy(output, log, &folders));
    Ok(())
}

/// Reads to the end even if the log cannot be written: the service fails on a closed pipe.
fn copy(output: impl Read, mut log: impl Write, folders: &[String]) {
    let mut output = BufReader::new(output);
    let mut line = Vec::new();
    while output
        .read_until(b'\n', &mut line)
        .is_ok_and(|read| read > 0)
    {
        let text = folders.iter().fold(
            String::from_utf8_lossy(&line).into_owned(),
            |text, folder| text.replace(folder, MODELS),
        );
        let _ = log.write_all(text.as_bytes());
        line.clear();
    }
}

/// The folder as the app passes it and as the service resolves it, each also the way Python quotes
/// it in errors. The longest comes first because one spelling can contain another.
fn spellings(folder: &Path) -> Vec<String> {
    let mut spellings: Vec<_> = [Some(folder.to_path_buf()), folder.canonicalize().ok()]
        .into_iter()
        .flatten()
        .map(|path| without_prefix(&path.to_string_lossy()))
        .flat_map(|path| [path.replace('\\', r"\\"), path])
        .collect();
    spellings.sort_by_key(|path| Reverse(path.len()));
    spellings
}

/// Windows resolves paths to a form with a prefix that the service leaves out.
fn without_prefix(path: &str) -> String {
    match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(path).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOLDER: &str = "/Users/someone/Models";

    fn logged(output: &[u8], folder: &str) -> String {
        let mut log = Vec::new();
        copy(output, &mut log, &spellings(Path::new(folder)));
        String::from_utf8(log).unwrap()
    }

    #[test]
    fn the_model_folder_is_left_out_and_every_message_stays() {
        let output = format!(
            "Loading DiT [mlx] — {FOLDER}/ace-music-flash/24af681c6be5/dit\n\
             No such file: '{FOLDER}/loras/ab/adapter_model.safetensors'\n\
             Dispatch: no space left"
        );
        assert_eq!(
            logged(output.as_bytes(), FOLDER),
            "Loading DiT [mlx] — <models>/ace-music-flash/24af681c6be5/dit\n\
             No such file: '<models>/loras/ab/adapter_model.safetensors'\n\
             Dispatch: no space left"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_model_folder_is_left_out_in_both_spellings() {
        let root = tempfile::tempdir().unwrap();
        let (folder, link) = (root.path().join("folder"), root.path().join("link"));
        std::fs::create_dir(&folder).unwrap();
        std::os::unix::fs::symlink(&folder, &link).unwrap();
        let resolved = folder.canonicalize().unwrap();
        let output = format!("{}/dit\n{}/loras\n", link.display(), resolved.display());
        assert_eq!(
            logged(output.as_bytes(), link.to_str().unwrap()),
            "<models>/dit\n<models>/loras\n"
        );
    }

    #[test]
    fn a_resolved_windows_folder_is_left_out_as_python_writes_it() {
        assert_eq!(without_prefix(r"\\?\UNC\nas\Models"), r"\\nas\Models");
        let output = br"Loading D:\Models\dit, missing: 'D:\\Models\\loras'";
        assert_eq!(
            logged(output, r"\\?\D:\Models"),
            r"Loading <models>\dit, missing: '<models>\\loras'"
        );
    }

    #[test]
    fn output_that_is_no_text_does_not_end_the_log() {
        assert_eq!(
            logged(b"\xff\nError: stopped\n", FOLDER),
            "\u{fffd}\nError: stopped\n"
        );
    }

    #[test]
    fn the_output_is_read_to_its_end_when_the_log_is_full() {
        let mut output = std::io::Cursor::new(b"one\ntwo\n");
        copy(&mut output, &mut [0u8; 1][..], &[]);
        assert_eq!(output.position(), 8);
    }
}
