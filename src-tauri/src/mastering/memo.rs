//! Measurements of files that did not change, so that proposals and previews measure each
//! track once. A file counts as unchanged while its length, its modification time and its first
//! bytes stay. Linked copies of a stem project share them, because they share the file itself.
use super::{audio::Source, profile::Profile, render::measure, work::Work};
use crate::error::Result;
use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    io::Read,
    path::Path,
    sync::{LazyLock, Mutex},
    time::SystemTime,
};

/// Enough for the tracks and originals of a few songs.
const KEPT: usize = 32;
const FIRST_BYTES: u64 = 64 * 1024;

type Key = (u64, SystemTime, u64);

static PROFILES: LazyLock<Mutex<HashMap<Key, Profile>>> = LazyLock::new(Mutex::default);

/// The profile of `file`, measured now or remembered. Remembered frames count as skipped work.
pub(super) fn measured(file: &Path, work: &Work) -> Result<Profile> {
    let key = key(file)?;
    if let Some(profile) = PROFILES.lock().unwrap().get(&key) {
        work.skip(Source::open(file)?.frames);
        return Ok(profile.clone());
    }
    let profile = measure(file, work)?;
    let mut profiles = PROFILES.lock().unwrap();
    if profiles.len() >= KEPT {
        profiles.clear();
    }
    profiles.insert(key, profile.clone());
    Ok(profile)
}

fn key(file: &Path) -> Result<Key> {
    let metadata = std::fs::metadata(file)?;
    let mut first = Vec::new();
    std::fs::File::open(file)?
        .take(FIRST_BYTES)
        .read_to_end(&mut first)?;
    let mut hasher = DefaultHasher::new();
    first.hash(&mut hasher);
    Ok((metadata.len(), metadata.modified()?, hasher.finish()))
}
