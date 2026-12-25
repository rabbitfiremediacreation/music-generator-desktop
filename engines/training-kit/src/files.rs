//! Files that are either complete or not there.

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    path::Path,
};

/// Let `write` fill a file next to `target` and put it there once it is complete. The ending
/// stays, because MLX tells formats apart by it.
pub fn replace(target: &Path, write: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let folder = target.parent().context("The file has no folder")?;
    let name = target.file_name().context("The file has no name")?;
    fs::create_dir_all(folder)?;
    let temporary = folder.join(format!("part-{}", name.to_string_lossy()));
    write(&temporary)?;
    File::open(&temporary)?.sync_all()?;
    Ok(fs::rename(temporary, target)?)
}

/// Put `source` at `target` without a second copy where the volume allows it.
pub fn share(source: &Path, target: &Path) -> Result<()> {
    replace(target, |temporary| {
        if temporary.exists() {
            fs::remove_file(temporary)?;
        }
        fs::hard_link(source, temporary).or_else(|_| fs::copy(source, temporary).map(|_| ()))?;
        Ok(())
    })
}

pub fn checksum(file: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    std::io::copy(&mut File::open(file)?, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}
