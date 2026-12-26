//! The voices the user brought along. Each one is a folder of its own in the app data.
use super::{checkpoint, index};
use crate::{
    error::{message, Result},
    stems::{file, managed_dir, valid_id},
    types::id,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const FOLDER: &str = "voices";
const DESCRIPTION: &str = "voice.json";
const CHECKPOINT: &str = "voice.pth";
const INDEX: &str = "voice.index";
const MAX_NAME: usize = 60;

#[derive(Serialize, Deserialize)]
struct Description {
    name: String,
}

#[derive(Serialize)]
pub struct Voice {
    pub id: String,
    pub name: String,
}

#[derive(Deserialize)]
pub struct Import {
    pub name: String,
    /// The user stated that they may use this voice.
    pub confirmed: bool,
}

impl Import {
    pub(super) fn validate(&self) -> Result<()> {
        if !self.confirmed {
            return Err(message("stem_voice_unconfirmed"));
        }
        if self.name.trim().chars().count() > MAX_NAME {
            return Err(message("stem_voice_name"));
        }
        Ok(())
    }
}

/// Files of one voice that passed all checks right now.
pub(super) struct Files {
    pub name: String,
    pub checkpoint: PathBuf,
    pub index: Option<PathBuf>,
}

pub(super) fn list(root: &Path) -> Result<Vec<Voice>> {
    let entries = match std::fs::read_dir(root.join("stems").join(FOLDER)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut voices: Vec<_> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|id| valid_id(id))
        .filter_map(|id| {
            let name = describe(&managed_dir(root, FOLDER, &id).ok()?).ok()?;
            Some(Voice { id, name })
        })
        .collect();
    voices.sort_by_cached_key(|voice| voice.name.to_lowercase());
    Ok(voices)
}

fn describe(folder: &Path) -> Result<String> {
    let bytes = std::fs::read(file(folder, DESCRIPTION)?)?;
    Ok(serde_json::from_slice::<Description>(&bytes)?.name)
}

/// Copy the picked files, check the copies and only then publish them as a voice.
pub(super) fn import(root: &Path, import: &Import, picked: &[PathBuf]) -> Result<Voice> {
    import.validate()?;
    let (checkpoint, index) = sort(picked)?;
    let bytes = limited_size(checkpoint, checkpoint::MAX_BYTES)?
        + index.map_or(Ok(0), |index| limited_size(index, index::MAX_BYTES))?;
    crate::download::ensure_space(root, bytes)?;
    let staging = crate::work_folder::create(root)?;
    std::fs::copy(checkpoint, staging.path().join(CHECKPOINT))?;
    if let Some(index) = index {
        std::fs::copy(index, staging.path().join(INDEX))?;
    }
    check(staging.path())?;
    let name = voice_name(&import.name, checkpoint);
    std::fs::write(
        staging.path().join(DESCRIPTION),
        serde_json::to_vec(&Description { name: name.clone() })?,
    )?;
    let id = id();
    let target = managed_dir(root, FOLDER, &id)?;
    std::fs::create_dir_all(target.parent().expect("voice folder"))?;
    std::fs::rename(staging.path(), target)?;
    Ok(Voice { id, name })
}

/// Exactly one voice, optionally with its index.
fn sort(picked: &[PathBuf]) -> Result<(&PathBuf, Option<&PathBuf>)> {
    let with = |wanted: &str| {
        picked
            .iter()
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case(wanted))
            })
            .collect::<Vec<_>>()
    };
    match (with("pth").as_slice(), with("index").as_slice()) {
        ([checkpoint], []) if picked.len() == 1 => Ok((checkpoint, None)),
        ([checkpoint], [index]) if picked.len() == 2 => Ok((checkpoint, Some(index))),
        _ => Err(message("stem_voice_files")),
    }
}

fn limited_size(path: &Path, limit: u64) -> Result<u64> {
    let metadata = path.metadata()?;
    if !metadata.is_file() || metadata.len() > limit {
        return Err(message("stem_voice_files"));
    }
    Ok(metadata.len())
}

fn voice_name(typed: &str, checkpoint: &Path) -> String {
    let typed = typed.trim();
    if typed.is_empty() {
        let stem = checkpoint.file_stem().unwrap_or_default();
        stem.to_string_lossy().chars().take(MAX_NAME).collect()
    } else {
        typed.to_owned()
    }
}

/// Check both files and that they were made for the same generation of voices.
fn check(folder: &Path) -> Result<(PathBuf, Option<PathBuf>)> {
    let checkpoint = file(folder, CHECKPOINT)?;
    let width = checkpoint::check(&checkpoint)?;
    if !folder.join(INDEX).exists() {
        return Ok((checkpoint, None));
    }
    let index = file(folder, INDEX)?;
    let found = index::check(&index)?;
    if width.is_some_and(|width| width != found) {
        return Err(message("stem_voice_mismatch"));
    }
    Ok((checkpoint, Some(index)))
}

/// Check a stored voice again, because its files may have been damaged since the import.
pub(super) fn open(root: &Path, id: &str) -> Result<Files> {
    let folder = managed_dir(root, FOLDER, id)?;
    let name = describe(&folder).map_err(|_| message("stem_voice_missing"))?;
    let (checkpoint, index) = check(&folder)?;
    Ok(Files {
        name,
        checkpoint,
        index,
    })
}

pub(super) fn remove(root: &Path, id: &str) -> Result<()> {
    let folder = managed_dir(root, FOLDER, id)?;
    if !folder.exists() {
        return Err(message("stem_voice_missing"));
    }
    Ok(std::fs::remove_dir_all(folder)?)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use zip::CompressionMethod;

    fn request(name: &str) -> Import {
        Import {
            name: name.into(),
            confirmed: true,
        }
    }

    pub(in crate::stems::voice) fn checkpoint(folder: &Path) -> PathBuf {
        let path = folder.join("My singer.pth");
        let pickle = checkpoint::tests::pickle(b"");
        checkpoint::tests::write(&path, &pickle, CompressionMethod::Stored);
        path
    }

    fn index(folder: &Path, width: u32) -> PathBuf {
        let path = folder.join(format!("{width}.index"));
        std::fs::write(&path, index::tests::index(width, 3, &[1, 2], 3)).unwrap();
        path
    }

    fn error<T>(result: Result<T>) -> String {
        result.err().unwrap().to_string()
    }

    #[test]
    fn imports_lists_and_removes_voices_without_touching_the_originals() {
        let (root, files) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = root.path();
        assert!(list(root).unwrap().is_empty());
        let voice = checkpoint(files.path());
        let features = index(files.path(), 768);
        let named = import(root, &request("  Zoe "), &[features.clone(), voice.clone()]).unwrap();
        let unnamed = import(root, &request(""), std::slice::from_ref(&voice)).unwrap();
        let names: Vec<_> = list(root).unwrap().into_iter().map(|v| v.name).collect();
        assert_eq!(names, ["My singer", "Zoe"]);
        assert!(open(root, &named.id).unwrap().index.is_some());
        assert!(open(root, &unnamed.id).unwrap().index.is_none());
        remove(root, &named.id).unwrap();
        assert_eq!(list(root).unwrap().len(), 1);
        assert_eq!(error(open(root, &named.id)), "stem_voice_missing");
        assert_eq!(error(remove(root, &named.id)), "stem_voice_missing");
        assert_eq!(error(remove(root, "../../songs")), "stem_invalid_id");
        assert!(voice.exists() && features.exists());
    }

    #[test]
    fn refuses_an_import_without_the_statement_or_with_a_long_name() {
        let (root, files) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let picked = [checkpoint(files.path())];
        let unconfirmed = Import {
            confirmed: false,
            ..request("Zoe")
        };
        let result = import(root.path(), &unconfirmed, &picked);
        assert_eq!(error(result), "stem_voice_unconfirmed");
        let result = import(root.path(), &request(&"x".repeat(MAX_NAME + 1)), &picked);
        assert_eq!(error(result), "stem_voice_name");
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_refused_file_leaves_nothing_behind() {
        let (root, files) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let voice = checkpoint(files.path());
        let wrong_index = index(files.path(), 256);
        let damaged = files.path().join("damaged.pth");
        std::fs::write(&damaged, b"PK\x03\x04").unwrap();
        for (picked, expected) in [
            (vec![], "stem_voice_files"),
            (vec![wrong_index.clone()], "stem_voice_files"),
            (vec![voice.clone(), voice.clone()], "stem_voice_files"),
            (vec![voice, wrong_index], "stem_voice_mismatch"),
            (vec![damaged], "stem_voice_checkpoint"),
        ] {
            let result = import(root.path(), &request("Zoe"), &picked);
            assert_eq!(error(result), expected);
        }
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_voice_damaged_after_the_import_is_refused() {
        let (root, files) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let voice = import(root.path(), &request(""), &[checkpoint(files.path())]).unwrap();
        let stored = managed_dir(root.path(), FOLDER, &voice.id).unwrap();
        std::fs::write(stored.join(CHECKPOINT), b"damaged").unwrap();
        assert_eq!(error(open(root.path(), &voice.id)), "stem_voice_checkpoint");
    }
}
