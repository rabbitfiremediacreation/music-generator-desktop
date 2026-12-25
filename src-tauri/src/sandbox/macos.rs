use crate::error::{message, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use objc2::{rc::Retained, runtime::Bool};
use objc2_foundation::{
    NSData, NSHomeDirectory, NSString, NSURLBookmarkCreationOptions as Creation,
    NSURLBookmarkResolutionOptions as Resolution, NSURL,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

struct Bookmarks {
    file: PathBuf,
    data: BTreeMap<String, Vec<u8>>,
    active: BTreeMap<String, Retained<NSURL>>,
    /// The folder outside the container that every engine may open, not only the app.
    shared: Option<PathBuf>,
}
static BOOKMARKS: OnceLock<Mutex<Bookmarks>> = OnceLock::new();

pub fn data_root() -> PathBuf {
    PathBuf::from(NSHomeDirectory().to_string())
        .join("Library/Application Support/de.alphatester.music-generator")
}

/// Restore user-selected directory grants before touching models or the library.
///
/// A grant that cannot be restored is kept: its drive may be connected again at the next start.
pub fn initialize(root: &Path) -> Result<()> {
    let file = root.join("folder-bookmarks.json");
    let mut data: BTreeMap<String, Vec<u8>> = if file.exists() {
        serde_json::from_slice(&std::fs::read(&file)?)?
    } else {
        BTreeMap::new()
    };
    let mut active = BTreeMap::new();
    for (path, bytes) in &mut data {
        let mut stale = Bool::NO;
        let result = unsafe {
            NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
                &NSData::with_bytes(bytes),
                Resolution::WithSecurityScope | Resolution::WithoutUI,
                None,
                &mut stale,
            )
        };
        match result {
            Ok(url) if unsafe { url.startAccessingSecurityScopedResource() } => {
                if stale.as_bool() {
                    *bytes = bookmark(&url, Creation::WithSecurityScope)?;
                }
                active.insert(path.clone(), url);
            }
            _ => {
                tracing::warn!(folder=%path, "Folder access could not be restored; connect its drive and restart, or select it again");
            }
        }
    }
    std::fs::write(&file, serde_json::to_vec(&data)?)?;
    let _ = BOOKMARKS.set(Mutex::new(Bookmarks {
        file,
        data,
        active,
        shared: None,
    }));
    Ok(())
}

fn bookmark(url: &NSURL, options: Creation) -> Result<Vec<u8>> {
    url.bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
        options, None, None,
    )
    .map(|data| data.to_vec())
    .map_err(|e| {
        message(format!(
            "Select this folder using Browse to allow access: {e}"
        ))
    })
}

/// A successful native folder selection grants session access; persist it for subsequent launches.
pub fn remember(path: &Path) -> Result<()> {
    let Some(store) = BOOKMARKS.get() else {
        return Ok(());
    };
    if path.starts_with(data_root()) {
        return Ok(());
    }
    let mut store = store.lock().unwrap();
    let key = path.to_string_lossy().into_owned();
    if store.active.contains_key(&key) {
        return Ok(());
    }
    let url = NSURL::fileURLWithPath(&NSString::from_str(&key));
    let bytes = bookmark(&url, Creation::WithSecurityScope)?;
    if unsafe { url.startAccessingSecurityScopedResource() } {
        store.active.insert(key.clone(), url);
    }
    store.data.insert(key, bytes);
    let temp = store.file.with_extension("json.tmp");
    std::fs::write(&temp, serde_json::to_vec(&store.data)?)?;
    std::fs::rename(temp, &store.file)?;
    Ok(())
}

/// Implicit security-scoped bookmarks transfer the parent's live Powerbox grant to the engine.
pub fn transfer(path: &Path) -> Result<String> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    Ok(STANDARD.encode(bookmark(&url, Creation::empty())?))
}

/// Give engines started from now on access to `folder`, next to their model folder.
pub fn share_with_engines(folder: &Path) {
    if let Some(store) = BOOKMARKS.get() {
        let outside = !folder.starts_with(data_root());
        store.lock().unwrap().shared = outside.then(|| folder.to_owned());
    }
}

/// The transferable grant for the folder of `share_with_engines`. Without it an engine still
/// starts, because most of them never open that folder.
pub(crate) fn shared_access() -> Option<String> {
    let folder = BOOKMARKS.get()?.lock().unwrap().shared.clone()?;
    transfer(&folder)
        .inspect_err(|error| tracing::warn!(%error, "Engines cannot open the media folder"))
        .ok()
}

/// Accept a grant from `transfer` for the rest of this process. The URL is never released,
/// because that would end the access.
pub(crate) fn accept(grant: &str) -> Result<()> {
    let bytes = STANDARD
        .decode(grant)
        .map_err(|error| message(error.to_string()))?;
    let url = unsafe {
        NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
            &NSData::with_bytes(&bytes),
            Resolution::WithoutUI,
            None,
            std::ptr::null_mut(),
        )
    }
    .map_err(|error| message(error.to_string()))?;
    unsafe { url.startAccessingSecurityScopedResource() };
    std::mem::forget(url);
    Ok(())
}

pub fn shutdown() {
    if let Some(store) = BOOKMARKS.get() {
        for url in std::mem::take(&mut store.lock().unwrap().active).into_values() {
            unsafe {
                url.stopAccessingSecurityScopedResource();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_engine_accepts_only_a_transferred_grant() {
        let folder = tempfile::tempdir().unwrap();
        accept(&transfer(folder.path()).unwrap()).unwrap();
        for broken in ["not base64", "YWJj"] {
            assert!(accept(broken).is_err(), "{broken}");
        }
    }
}
