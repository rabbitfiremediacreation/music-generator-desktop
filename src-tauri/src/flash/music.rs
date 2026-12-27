//! Whether two results hold the same music. The music tokens decide that; both engines keep
//! them with their intermediate results.
use super::{
    layout::Layout,
    retake::{engine_of, session_of},
    service::Engine,
};
use crate::{
    db::Database,
    error::{message, Result},
    types::Song,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::Path};

#[cfg(test)]
pub(super) mod tests;

/// What another rendition of a song has to match.
#[derive(Debug, PartialEq)]
pub(crate) struct Original {
    pub music: String,
    /// The session whose written music the engine renders again. Without it the engine writes
    /// the music anew.
    pub session: Option<String>,
}

/// Look up the music of a finished song. Older songs do not name it, so it is read from their
/// intermediate results. Without either nobody could tell whether a rendition is the same song.
pub(crate) fn original(db: &Database, song: &Song) -> Result<Original> {
    let layout = Layout::for_library(db)?;
    let engine = engine_of(song);
    let session = session_of(song, &layout);
    let named = song.result_meta.as_ref();
    let named = named.and_then(|meta| meta["flash"]["music"].as_str());
    let music = named.map(str::to_owned).or_else(|| {
        let session = session.as_deref()?;
        fingerprint(engine, &layout, session)
    });
    Ok(Original {
        music: music.ok_or_else(|| message("flash_quality_unverifiable"))?,
        session: session.filter(|_| engine == Engine::Native),
    })
}

/// Identify the music tokens a session wrote.
pub(super) fn fingerprint(engine: Engine, layout: &Layout, session: &str) -> Option<String> {
    let folder = engine.sessions(layout).join("versions").join(session);
    let saved: Value =
        serde_json::from_reader(File::open(folder.join("session.json")).ok()?).ok()?;
    let tokens = match engine {
        Engine::Native => saved["state"]["music"].clone(),
        Engine::Official => {
            let checkpoint = Path::new(saved["checkpoint"].as_str()?).file_name()?;
            checkpoint_header(&folder.join(checkpoint))?["state"]["music_tokens"].clone()
        }
    };
    let written = tokens.as_array().is_some_and(|tokens| !tokens.is_empty());
    written.then(|| format!("{:x}", Sha256::digest(tokens.to_string())))
}

/// Read the JSON text that the publisher's service stores in its NumPy archive: a preamble of
/// 10 bytes that ends with the length of the header, the header, and the text as UTF-32.
fn checkpoint_header(file: &Path) -> Option<Value> {
    let mut archive = zip::ZipArchive::new(File::open(file).ok()?).ok()?;
    let mut array = Vec::new();
    let mut entry = archive.by_name("metadata.npy").ok()?;
    entry.read_to_end(&mut array).ok()?;
    let header = u16::from_le_bytes(array.get(8..10)?.try_into().ok()?);
    let (units, _) = array.get(10 + usize::from(header)..)?.as_chunks();
    let text = units.iter().map(|unit| u32::from_le_bytes(*unit));
    let text: Option<String> = text.map(char::from_u32).collect();
    serde_json::from_str(&text?).ok()
}
