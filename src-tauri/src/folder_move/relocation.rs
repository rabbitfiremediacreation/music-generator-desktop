use super::Plan;
use crate::{
    error::{Error, Result},
    import::ImportProgress,
};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;

enum Transfer {
    /// Same volume: the file was renamed and can be renamed back.
    Renamed,
    /// Other volume: a copy exists next to the untouched original.
    Copied,
}

struct Moved {
    source: PathBuf,
    destination: PathBuf,
    transfer: Transfer,
    /// Checksum-cache key of the original, captured before it moved.
    proof: Option<String>,
}

/// Managed files moved into a new folder; dropping it uncommitted restores the old folder.
pub(crate) struct Relocation {
    old: PathBuf,
    moved: Vec<Moved>,
    committed: bool,
}

impl Relocation {
    /// Move every planned file, renaming within a volume and copying across volumes.
    pub(crate) fn run(
        old: &Path,
        target: &Path,
        plan: &Plan,
        cancel: &CancellationToken,
        progress: &dyn Fn(ImportProgress),
    ) -> Result<Self> {
        let mut relocation = Self {
            old: old.to_owned(),
            moved: Vec::new(),
            committed: false,
        };
        let mut update = ImportProgress {
            phase: "copying",
            copied_bytes: 0,
            total_bytes: plan.bytes,
            files: 0,
            total_files: plan.moves.len(),
        };
        progress(update.clone());
        for file in &plan.moves {
            if cancel.is_cancelled() {
                return Err(Error::Cancelled);
            }
            let source = old.join(file);
            let destination = target.join(file);
            let proof = source
                .canonicalize()
                .ok()
                .map(|path| path.to_string_lossy().into_owned());
            std::fs::create_dir_all(destination.parent().expect("managed file parent"))?;
            let transfer = if std::fs::rename(&source, &destination).is_ok() {
                update.copied_bytes += destination.metadata()?.len();
                Transfer::Renamed
            } else {
                copy(&source, &destination, cancel, &mut update, progress)?;
                Transfer::Copied
            };
            relocation.moved.push(Moved {
                source,
                destination,
                transfer,
                proof,
            });
            update.files += 1;
            progress(update.clone());
        }
        update.phase = "committing";
        progress(update);
        Ok(relocation)
    }

    /// Keep the new files, remove copied originals and empty folders, and return the
    /// checksum-cache keys that now belong to the moved files.
    pub(crate) fn commit(mut self) -> Vec<(String, PathBuf)> {
        self.committed = true;
        let mut proofs = Vec::new();
        for moved in std::mem::take(&mut self.moved) {
            if matches!(moved.transfer, Transfer::Copied) {
                if let Err(error) = std::fs::remove_file(&moved.source) {
                    tracing::warn!(%error, path = %moved.source.display(), "File moved; old copy could not be removed");
                }
            }
            remove_empty_parents(&self.old, &moved.source);
            if let Some(proof) = moved.proof {
                proofs.push((proof, moved.destination));
            }
        }
        proofs
    }
}

impl Drop for Relocation {
    fn drop(&mut self) {
        if self.committed {
            return;
        }
        for moved in self.moved.iter().rev() {
            let restored = match moved.transfer {
                Transfer::Renamed => std::fs::rename(&moved.destination, &moved.source),
                Transfer::Copied => std::fs::remove_file(&moved.destination),
            };
            if let Err(error) = restored {
                tracing::warn!(%error, path = %moved.destination.display(), "File move could not be rolled back");
            }
        }
    }
}

/// Copy in chunks so cancellation stays responsive and keep the modification time,
/// which the checksum cache compares.
pub(crate) fn copy(
    source: &Path,
    destination: &Path,
    cancel: &CancellationToken,
    update: &mut ImportProgress,
    progress: &dyn Fn(ImportProgress),
) -> Result<()> {
    let mut input = std::fs::File::open(source)?;
    let modified = input.metadata()?.modified()?;
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)?;
    let written = (|| {
        let mut buffer = vec![0u8; 1024 * 1024];
        loop {
            if cancel.is_cancelled() {
                return Err(Error::Cancelled);
            }
            let size = input.read(&mut buffer)?;
            if size == 0 {
                break;
            }
            output.write_all(&buffer[..size])?;
            update.copied_bytes += size as u64;
            progress(update.clone());
        }
        output.set_modified(modified)?;
        output.sync_all()?;
        Ok(())
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(destination);
    }
    written
}

fn remove_empty_parents(root: &Path, file: &Path) {
    let mut folder = file.parent();
    while let Some(current) = folder.filter(|current| *current != root && current.starts_with(root))
    {
        if std::fs::remove_dir(current).is_err() {
            break;
        }
        folder = current.parent();
    }
}
