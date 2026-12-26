//! The voices the user brought along. Each one is a folder of its own in the app data.
use super::{checkpoint, index, recording};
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
const RECORDING: &str = "voice.wav";
const MAX_NAME: usize = 60;

/// What a voice consists of decides how the engine imitates it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Recording,
    Rvc,
}

impl Kind {
    pub(super) const ALL: [Self; 2] = [Self::Recording, Self::Rvc];

    /// Name of the model family in audio.cpp.
    pub(super) const fn family(self) -> &'static str {
        match self {
            Self::Recording => "soulx_singer",
            Self::Rvc => "rvc",
        }
    }

    fn of(folder: &Path) -> Self {
        if folder.join(RECORDING).exists() {
            Self::Recording
        } else {
            Self::Rvc
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Description {
    name: String,
}

#[derive(Serialize)]
pub struct Voice {
    pub id: String,
    pub name: String,
    pub kind: Kind,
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

/// Files of one voice.
#[derive(Debug, PartialEq)]
pub(super) enum Files<P> {
    Recording(P),
    Rvc { checkpoint: P, index: Option<P> },
}

impl<P> Files<P> {
    pub(super) const fn kind(&self) -> Kind {
        match self {
            Self::Recording(_) => Kind::Recording,
            Self::Rvc { .. } => Kind::Rvc,
        }
    }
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
            let folder = managed_dir(root, FOLDER, &id).ok()?;
            let name = describe(&folder).ok()?;
            let kind = Kind::of(&folder);
            Some(Voice { id, name, kind })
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
/// A recording has to be a WAV file already.
pub(super) fn import(root: &Path, import: &Import, picked: &[PathBuf]) -> Result<Voice> {
    import.validate()?;
    let files = sort(picked)?;
    let staging = crate::work_folder::create(root)?;
    let source = match files {
        Files::Recording(wav) => {
            recording::cut(wav, &staging.path().join(RECORDING))?;
            wav
        }
        Files::Rvc { checkpoint, index } => {
            copy_rvc(root, checkpoint, index, staging.path())?;
            checkpoint
        }
    };
    let name = voice_name(&import.name, source);
    std::fs::write(
        staging.path().join(DESCRIPTION),
        serde_json::to_vec(&Description { name: name.clone() })?,
    )?;
    let id = id();
    let target = managed_dir(root, FOLDER, &id)?;
    std::fs::create_dir_all(target.parent().expect("voice folder"))?;
    std::fs::rename(staging.path(), target)?;
    let kind = files.kind();
    Ok(Voice { id, name, kind })
}

fn copy_rvc(root: &Path, checkpoint: &Path, index: Option<&PathBuf>, folder: &Path) -> Result<()> {
    let bytes = limited_size(checkpoint, checkpoint::MAX_BYTES)?
        + index.map_or(Ok(0), |index| limited_size(index, index::MAX_BYTES))?;
    crate::download::ensure_space(root, bytes)?;
    std::fs::copy(checkpoint, folder.join(CHECKPOINT))?;
    if let Some(index) = index {
        std::fs::copy(index, folder.join(INDEX))?;
    }
    check(folder).map(drop)
}

/// Exactly one voice: a recording, or a trained voice optionally with its index.
fn sort(picked: &[PathBuf]) -> Result<Files<&PathBuf>> {
    let with = |wanted: &str| {
        picked
            .iter()
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case(wanted))
            })
            .collect::<Vec<_>>()
    };
    match (
        with("wav").as_slice(),
        with("pth").as_slice(),
        with("index").as_slice(),
    ) {
        ([wav], [], []) if picked.len() == 1 => Ok(Files::Recording(wav)),
        ([], [checkpoint], index @ ([] | [_])) if picked.len() == 1 + index.len() => {
            Ok(Files::Rvc {
                checkpoint,
                index: index.first().copied(),
            })
        }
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

fn voice_name(typed: &str, source: &Path) -> String {
    let typed = typed.trim();
    if typed.is_empty() {
        let stem = source.file_stem().unwrap_or_default();
        stem.to_string_lossy().chars().take(MAX_NAME).collect()
    } else {
        typed.to_owned()
    }
}

/// Check the files of a voice. Both files of a trained voice must be made for the same generation.
fn check(folder: &Path) -> Result<Files<PathBuf>> {
    if Kind::of(folder) == Kind::Recording {
        let recording = file(folder, RECORDING)?;
        recording::check(&recording)?;
        return Ok(Files::Recording(recording));
    }
    let checkpoint = file(folder, CHECKPOINT)?;
    let width = checkpoint::check(&checkpoint)?;
    if !folder.join(INDEX).exists() {
        let index = None;
        return Ok(Files::Rvc { checkpoint, index });
    }
    let index = file(folder, INDEX)?;
    let found = index::check(&index)?;
    if width.is_some_and(|width| width != found) {
        return Err(message("stem_voice_mismatch"));
    }
    let index = Some(index);
    Ok(Files::Rvc { checkpoint, index })
}

/// Name and files of a stored voice. They are checked again, because they may have been damaged since the import.
pub(super) fn open(root: &Path, id: &str) -> Result<(String, Files<PathBuf>)> {
    let folder = managed_dir(root, FOLDER, id)?;
    let name = describe(&folder).map_err(|_| message("stem_voice_missing"))?;
    Ok((name, check(&folder)?))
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
        let has_index = |id: &str| match open(root, id).unwrap().1 {
            Files::Rvc { index, .. } => index.is_some(),
            Files::Recording(_) => unreachable!(),
        };
        assert!(has_index(&named.id));
        assert!(!has_index(&unnamed.id));
        remove(root, &named.id).unwrap();
        assert_eq!(list(root).unwrap().len(), 1);
        assert_eq!(error(open(root, &named.id)), "stem_voice_missing");
        assert_eq!(error(remove(root, &named.id)), "stem_voice_missing");
        assert_eq!(error(remove(root, "../../songs")), "stem_invalid_id");
        assert!(voice.exists() && features.exists());
    }

    #[test]
    fn a_recording_becomes_a_voice_named_after_its_file() {
        let (root, files) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = root.path();
        let wav = files.path().join("My voice.wav");
        recording::tests::write(&wav, 48_000, [1, 10, 1]);
        let voice = import(root, &request(""), std::slice::from_ref(&wav)).unwrap();
        assert_eq!(voice.name, "My voice");
        assert!(list(root).unwrap()[0].kind == Kind::Recording);
        assert_eq!(open(root, &voice.id).unwrap().1.kind(), Kind::Recording);
        let stored = managed_dir(root, FOLDER, &voice.id).unwrap();
        std::fs::write(stored.join(RECORDING), b"damaged").unwrap();
        assert_eq!(error(open(root, &voice.id)), "stem_voice_recording");
        assert!(wav.exists());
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
        let short = files.path().join("short.wav");
        recording::tests::write(&short, 44_100, [0, 3, 0]);
        for (picked, expected) in [
            (vec![], "stem_voice_files"),
            (vec![wrong_index.clone()], "stem_voice_files"),
            (vec![voice.clone(), voice.clone()], "stem_voice_files"),
            (vec![voice.clone(), short.clone()], "stem_voice_files"),
            (vec![voice, wrong_index], "stem_voice_mismatch"),
            (vec![short], "stem_voice_short"),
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
