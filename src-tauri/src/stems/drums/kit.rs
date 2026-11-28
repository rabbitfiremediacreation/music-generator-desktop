use super::{
    model::{Kit, Pad, PadSettings, SampleRef},
    sample::{self, Sample},
};
use crate::error::{message, Result};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

const MAX_SAMPLE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_USER_KITS: usize = 200;

macro_rules! fischer {
    ($name:literal) => {
        (
            concat!("tr808-fischer/", $name),
            include_bytes!(concat!(
                "../../../resources/drum-kits/tr808-fischer/",
                $name,
                ".wav"
            ))
            .as_slice(),
        )
    };
}

/// CC0 TR-808 one-shots by Michael Fischer; provenance is listed in THIRD_PARTY_NOTICES.md.
const BUILTIN_SAMPLES: [(&str, &[u8]); 7] = [
    fischer!("bd5025"),
    fischer!("bd2575"),
    fischer!("sd5050"),
    fischer!("sd2575"),
    fischer!("ch"),
    fischer!("oh25"),
    fischer!("oh75"),
];

pub(crate) fn builtin_sample(name: &str) -> Option<&'static [u8]> {
    BUILTIN_SAMPLES
        .iter()
        .find(|(id, _)| *id == name)
        .map(|(_, bytes)| *bytes)
}

fn builtin_kit(id: &str, name: &str, samples: [&str; 4]) -> Kit {
    let mut pads = samples.map(|sample| PadSettings::new(SampleRef::Builtin(sample.into())));
    pads[Pad::OpenHat.index()].choke = true;
    Kit {
        id: id.into(),
        name: name.into(),
        pads,
    }
}

/// Factory kits: a tight and a long-decay voicing of the same 808 recordings.
pub(crate) fn builtin_kits() -> Vec<Kit> {
    vec![
        builtin_kit(
            "builtin-808-punch",
            "808 Punch",
            [
                "tr808-fischer/bd5025",
                "tr808-fischer/sd5050",
                "tr808-fischer/ch",
                "tr808-fischer/oh25",
            ],
        ),
        builtin_kit(
            "builtin-808-boom",
            "808 Boom",
            [
                "tr808-fischer/bd2575",
                "tr808-fischer/sd2575",
                "tr808-fischer/ch",
                "tr808-fischer/oh75",
            ],
        ),
    ]
}

fn samples_dir(root: &Path) -> PathBuf {
    root.join("stems").join("drum-samples")
}

fn kits_dir(root: &Path) -> PathBuf {
    root.join("stems").join("drum-kits")
}

fn custom_path(root: &Path, digest: &str) -> Result<PathBuf> {
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(message("stem_drum_sample_missing"));
    }
    Ok(samples_dir(root).join(format!("{digest}.wav")))
}

/// Copy a validated WAV into app storage under its SHA-256 so kits survive moved files.
pub(crate) fn import_sample(root: &Path, input: &Path) -> Result<String> {
    if std::fs::metadata(input)?.len() > MAX_SAMPLE_BYTES {
        return Err(message("stem_drum_sample_invalid"));
    }
    let bytes = std::fs::read(input)?;
    sample::decode(&bytes)?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    let target = custom_path(root, &digest)?;
    if !target.exists() {
        std::fs::create_dir_all(samples_dir(root))?;
        let staging = tempfile::NamedTempFile::new_in(samples_dir(root))?;
        std::fs::write(staging.path(), &bytes)?;
        staging.persist(&target).map_err(|error| error.error)?;
    }
    Ok(digest)
}

/// Decode every distinct sample a kit refers to once per render.
pub(crate) fn load(root: &Path, kit: &Kit) -> Result<HashMap<SampleRef, Sample>> {
    let mut samples = HashMap::new();
    for pad in &kit.pads {
        if samples.contains_key(&pad.sample) {
            continue;
        }
        let decoded = match &pad.sample {
            SampleRef::Builtin(name) => sample::decode(
                builtin_sample(name).ok_or_else(|| message("stem_drum_sample_missing"))?,
            )?,
            SampleRef::Custom(digest) => sample::decode(
                &std::fs::read(custom_path(root, digest)?)
                    .map_err(|_| message("stem_drum_sample_missing"))?,
            )?,
        };
        samples.insert(pad.sample.clone(), decoded);
    }
    Ok(samples)
}

/// Factory kits first, then saved user kits by name.
pub(crate) fn list(root: &Path) -> Result<Vec<Kit>> {
    let mut user = Vec::new();
    if let Ok(entries) = std::fs::read_dir(kits_dir(root)) {
        for entry in entries.flatten().take(MAX_USER_KITS) {
            let Ok(bytes) = std::fs::read(entry.path()) else {
                continue;
            };
            if let Ok(kit) = serde_json::from_slice::<Kit>(&bytes) {
                if kit.validate().is_ok() && user_kit_id(&kit.id) {
                    user.push(kit);
                }
            }
        }
    }
    user.sort_by_key(|kit| kit.name.to_lowercase());
    Ok(builtin_kits().into_iter().chain(user).collect())
}

fn user_kit_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Store a user kit; factory ids are copied to a fresh id so presets stay untouched.
pub(crate) fn save(root: &Path, mut kit: Kit) -> Result<Kit> {
    kit.validate()?;
    if !user_kit_id(&kit.id) {
        kit.id = crate::types::id();
    }
    for pad in &kit.pads {
        if let SampleRef::Custom(digest) = &pad.sample {
            if !custom_path(root, digest)?.is_file() {
                return Err(message("stem_drum_sample_missing"));
            }
        }
    }
    std::fs::create_dir_all(kits_dir(root))?;
    let staging = tempfile::NamedTempFile::new_in(kits_dir(root))?;
    std::fs::write(staging.path(), serde_json::to_vec_pretty(&kit)?)?;
    staging
        .persist(kits_dir(root).join(format!("{}.json", kit.id)))
        .map_err(|error| error.error)?;
    Ok(kit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_kits_are_valid_and_choke_open_hats() {
        for kit in builtin_kits() {
            kit.validate().unwrap();
            assert!(kit.pad(Pad::OpenHat).choke);
            assert!(!kit.pad(Pad::ClosedHat).choke);
        }
    }

    #[test]
    fn imported_samples_are_content_addressed() {
        let root = tempfile::tempdir().unwrap();
        let input = root.path().join("hit.wav");
        std::fs::write(&input, sample::test_wav(44_100, 1, &[1000, -1000])).unwrap();
        let first = import_sample(root.path(), &input).unwrap();
        let second = import_sample(root.path(), &input).unwrap();
        assert_eq!(first, second);
        assert!(custom_path(root.path(), &first).unwrap().is_file());
    }

    #[test]
    fn invalid_samples_are_not_imported() {
        let root = tempfile::tempdir().unwrap();
        let input = root.path().join("hit.wav");
        std::fs::write(&input, b"noise").unwrap();
        assert!(import_sample(root.path(), &input).is_err());
    }

    #[test]
    fn saved_kits_list_after_factory_kits() {
        let root = tempfile::tempdir().unwrap();
        let input = root.path().join("hit.wav");
        std::fs::write(&input, sample::test_wav(44_100, 1, &[1000])).unwrap();
        let digest = import_sample(root.path(), &input).unwrap();
        let mut kit = builtin_kits().remove(0);
        kit.name = "Mein Kit".into();
        kit.pads[0].sample = SampleRef::Custom(digest);
        let saved = save(root.path(), kit).unwrap();
        assert!(user_kit_id(&saved.id));
        let kits = list(root.path()).unwrap();
        assert_eq!(kits.len(), 3);
        assert_eq!(kits[2], saved);
        assert_eq!(load(root.path(), &saved).unwrap().len(), 4);
    }

    #[test]
    fn kits_with_missing_samples_are_refused() {
        let root = tempfile::tempdir().unwrap();
        let mut kit = builtin_kits().remove(0);
        kit.pads[0].sample = SampleRef::Custom("a".repeat(64));
        assert!(save(root.path(), kit).is_err());
    }
}
