use crate::error::{message, Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Instant, UNIX_EPOCH},
};
use tokio::io::AsyncReadExt;
use tokio_util::sync::CancellationToken;

#[derive(Debug, PartialEq, Eq)]
pub enum Verification {
    Cached,
    Hashed,
    Invalid,
}

#[derive(Serialize, Deserialize, Default)]
struct Entries {
    entries: HashMap<String, (String, u64, u128)>,
}

static CACHE_WRITES: Mutex<()> = Mutex::new(());

fn read_entries(file: &Path) -> Entries {
    std::fs::read(file)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Hugging Face states a SHA-256 only for large files. Small pinned files carry the Git object id
/// of their immutable revision instead, written as `git:<sha1>`.
const GIT_DIGEST: &str = "git:";

async fn matches_digest(
    path: &Path,
    expected: &str,
    cancel: &CancellationToken,
    progress: impl Fn(u64, u64),
) -> Result<bool> {
    let Some(object) = expected.strip_prefix(GIT_DIGEST) else {
        return Ok(hash_file_with_progress(path, cancel, progress).await? == expected);
    };
    let content = tokio::fs::read(path).await?;
    let mut hash = sha1::Sha1::new();
    hash.update(format!("blob {}\0", content.len()));
    hash.update(&content);
    progress(content.len() as u64, content.len() as u64);
    Ok(format!("{:x}", hash.finalize()) == object)
}

pub struct ModelVerifier {
    file: PathBuf,
    cache: Entries,
}

fn stamp(path: &Path) -> Result<(u64, u128)> {
    let metadata = path.metadata()?;
    if !metadata.is_file() {
        return Err(message("Model is not a regular file"));
    }
    Ok((
        metadata.len(),
        metadata
            .modified()?
            .duration_since(UNIX_EPOCH)
            .map_err(|e| message(e.to_string()))?
            .as_nanos(),
    ))
}

impl ModelVerifier {
    /// Read the existing proof without hashing large files when opening the picker.
    pub fn is_verified(&self, path: &Path, expected: &str) -> bool {
        let Ok(path) = path.canonicalize() else {
            return false;
        };
        let Ok((length, modified)) = stamp(&path) else {
            return false;
        };
        self.cache.entries.get(path.to_string_lossy().as_ref())
            == Some(&(expected.to_owned(), length, modified))
    }

    pub fn open(root: &Path) -> Self {
        let file = root.join("verified-models.json");
        let cache = read_entries(&file);
        Self { file, cache }
    }

    pub(crate) fn forget(&mut self, paths: &[PathBuf]) -> Result<()> {
        self.update(|entries| {
            let before = entries.len();
            for path in paths {
                entries.remove(path.to_string_lossy().as_ref());
            }
            Ok(entries.len() != before)
        })
    }

    // Persist each successful check, so retries and subsequent launches reuse completed work.
    pub async fn verify(
        &mut self,
        path: &Path,
        expected: &str,
        cancel: &CancellationToken,
        progress: impl Fn(u64, u64),
    ) -> Result<Verification> {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let path = path.canonicalize()?;
        let (length, modified) = stamp(&path)?;
        let key = path.to_string_lossy().into_owned();
        let entry = (expected.to_owned(), length, modified);
        if self.cache.entries.get(&key) == Some(&entry) {
            return Ok(Verification::Cached);
        }
        self.cache = read_entries(&self.file);
        if self.cache.entries.get(&key) == Some(&entry) {
            return Ok(Verification::Cached);
        }
        let valid = matches_digest(&path, expected, cancel, progress).await?;
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        if stamp(&path)? != (length, modified) {
            return Err(message("Model changed during verification; retry"));
        }
        if !valid {
            self.update(|entries| Ok(entries.remove(&key).is_some()))?;
            return Ok(Verification::Invalid);
        }
        self.update(|entries| {
            entries.insert(key, entry);
            Ok(true)
        })?;
        Ok(Verification::Hashed)
    }

    // Preserve the checksum proof when a verified partial download becomes a model file.
    pub(crate) fn promote(&mut self, partial: &Path, target: &Path) -> Result<()> {
        let key = partial.canonicalize()?.to_string_lossy().into_owned();
        let entry = self
            .cache
            .entries
            .get(&key)
            .cloned()
            .ok_or_else(|| message("Download has not been verified"))?;
        if stamp(partial)? != (entry.1, entry.2) {
            return Err(message("Download changed after verification"));
        }
        self.update(|entries| {
            std::fs::rename(partial, target)?;
            entries.remove(&key);
            entries.insert(target.canonicalize()?.to_string_lossy().into_owned(), entry);
            Ok(true)
        })
    }

    /// Carry checksum proofs from old cache keys to moved files whose size and time match.
    pub(crate) fn relocate(&mut self, moves: &[(String, PathBuf)]) -> Result<()> {
        self.update(|entries| {
            let mut changed = false;
            for (old, path) in moves {
                let Some(entry) = entries.remove(old) else {
                    continue;
                };
                changed = true;
                if stamp(path).is_ok_and(|current| current == (entry.1, entry.2)) {
                    entries.insert(path.canonicalize()?.to_string_lossy().into_owned(), entry);
                }
            }
            Ok(changed)
        })
    }

    /// Merge the latest proofs so independent verifiers cannot overwrite each other's entries.
    fn update(
        &mut self,
        update: impl FnOnce(&mut HashMap<String, (String, u64, u128)>) -> Result<bool>,
    ) -> Result<()> {
        let _lock = CACHE_WRITES.lock().unwrap();
        let mut cache = read_entries(&self.file);
        if update(&mut cache.entries)? {
            let temporary = self.file.with_extension("json.tmp");
            std::fs::write(&temporary, serde_json::to_vec(&cache)?)?;
            std::fs::rename(temporary, &self.file)?;
        }
        self.cache = cache;
        Ok(())
    }
}

pub(crate) async fn hash_file_with_progress(
    path: &Path,
    cancel: &CancellationToken,
    progress: impl Fn(u64, u64),
) -> Result<String> {
    let mut file = tokio::fs::File::open(path).await?;
    let total = file.metadata().await?.len();
    let mut buffer = vec![0; 4 * 1024 * 1024];
    let mut hash = Sha256::new();
    let mut read = 0;
    let mut last = Instant::now();
    progress(0, total);
    loop {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let size = file.read(&mut buffer).await?;
        if size == 0 {
            break;
        }
        hash.update(&buffer[..size]);
        read += size as u64;
        if last.elapsed().as_millis() >= 200 {
            progress(read, total);
            last = Instant::now();
        }
    }
    progress(read, total);
    Ok(format!("{:x}", hash.finalize()))
}

/// Place small files that count as the verified models of `selections`, without hashing anything.
#[cfg(test)]
pub(crate) fn install_for_test(
    data: &Path,
    models: &Path,
    selections: &[crate::catalog::Selection],
) {
    let files: Vec<_> = selections
        .iter()
        .flat_map(|selection| crate::catalog::required(selection).unwrap())
        .map(|asset| {
            let path = models.join(asset.file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, b"verified model fixture").unwrap();
            (path, asset.sha256)
        })
        .collect();
    mark_for_test(data, &files);
}

/// Let existing files count as verified with the given checksums, and no others.
#[cfg(test)]
pub(crate) fn mark_for_test(data: &Path, files: &[(PathBuf, String)]) {
    let entries: serde_json::Map<_, _> = files
        .iter()
        .map(|(path, sha256)| {
            let (length, modified) = stamp(path).unwrap();
            (
                path.canonicalize().unwrap().to_string_lossy().into_owned(),
                serde_json::json!([sha256, length, modified]),
            )
        })
        .collect();
    let verified = serde_json::json!({ "entries": entries });
    std::fs::write(data.join("verified-models.json"), verified.to_string()).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn pinned_git_objects_are_verified_by_their_object_id() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("config.json");
        std::fs::write(&file, b"hello\n").unwrap();
        let cancel = CancellationToken::new();
        let mut verifier = ModelVerifier::open(root.path());
        let valid = "git:ce013625030ba8dba906f756967f9e9ca394464a";
        let outcome = verifier.verify(&file, valid, &cancel, |_, _| {}).await;
        assert_eq!(outcome.unwrap(), Verification::Hashed);
        std::fs::write(&file, b"changed\n").unwrap();
        let outcome = verifier.verify(&file, valid, &cancel, |_, _| {}).await;
        assert_eq!(outcome.unwrap(), Verification::Invalid);
    }

    #[tokio::test]
    async fn independent_verifiers_preserve_each_others_new_proofs() {
        let root = tempfile::tempdir().unwrap();
        let first = root.path().join("first.gguf");
        let second = root.path().join("second.gguf");
        std::fs::write(&first, b"first model").unwrap();
        std::fs::write(&second, b"second model").unwrap();
        let first_hash = format!("{:x}", Sha256::digest(b"first model"));
        let second_hash = format!("{:x}", Sha256::digest(b"second model"));
        let cancel = CancellationToken::new();
        let mut first_verifier = ModelVerifier::open(root.path());
        let mut second_verifier = ModelVerifier::open(root.path());
        let (left, right) = tokio::join!(
            first_verifier.verify(&first, &first_hash, &cancel, |_, _| {}),
            second_verifier.verify(&second, &second_hash, &cancel, |_, _| {}),
        );
        assert_eq!(left.unwrap(), Verification::Hashed);
        assert_eq!(right.unwrap(), Verification::Hashed);
        let verifier = ModelVerifier::open(root.path());
        assert!(verifier.is_verified(&first, &first_hash));
        assert!(verifier.is_verified(&second, &second_hash));
    }
}
