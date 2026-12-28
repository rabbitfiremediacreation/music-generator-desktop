//! Measurements of files that did not change, so that proposals and previews measure each
//! track once. Only the content counts: tracks of one song often have the same length, begin with
//! the same silence and are written at the same moment. Linked copies of a stem project share
//! their measurements, because they have the same content.
use super::{audio::Source, profile::Profile, render::measure, work::Work};
use crate::error::Result;
use std::{
    collections::HashMap,
    fs::File,
    hash::{DefaultHasher, Hasher},
    io::Read,
    path::Path,
    sync::{LazyLock, Mutex},
};

#[cfg(test)]
mod tests;

/// Enough for the tracks and originals of a few songs.
const KEPT: usize = 32;
/// Read at once, small enough to notice a cancellation right away.
const CHUNK_BYTES: usize = 1024 * 1024;

static PROFILES: LazyLock<Mutex<HashMap<u64, Profile>>> = LazyLock::new(Mutex::default);

/// The profile of `file`, measured now or remembered. Remembered frames count as skipped work.
pub(super) fn measured(file: &Path, work: &Work) -> Result<Profile> {
    let key = key(file, work)?;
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

/// Tells files with different content apart, wherever they differ.
fn key(file: &Path, work: &Work) -> Result<u64> {
    let mut file = File::open(file)?;
    let mut chunk = vec![0; CHUNK_BYTES];
    let mut hasher = DefaultHasher::new();
    loop {
        work.check()?;
        match file.read(&mut chunk)? {
            0 => return Ok(hasher.finish()),
            bytes => hasher.write(&chunk[..bytes]),
        }
    }
}
