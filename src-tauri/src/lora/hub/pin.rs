use super::{config_name, digest, relative, Adapter, Repository, Result, Source};
use crate::{
    error::{message, Error},
    lora::catalog::{Entry, FilePin, FileRole},
};

pub(super) fn mismatch() -> Error {
    message("lora_catalog_pin_mismatch")
}

pub(super) fn source_error(error: Error, pinned: bool) -> Error {
    if pinned
        && (matches!(&error, Error::Message(key) if key == "lora_invalid_source")
            || matches!(&error, Error::Http(cause) if cause.status() == Some(reqwest::StatusCode::NOT_FOUND)))
    {
        mismatch()
    } else {
        error
    }
}

pub(super) fn check_source(source: &Source, entry: &Entry) -> Result<()> {
    if source.id() != entry.app_adapter_id {
        return Err(mismatch());
    }
    Ok(())
}

/// Verify Hub metadata before inspecting any file at the pinned revision.
pub(super) fn check_repository<'a>(
    repository: &Repository,
    source: &Source,
    provider: &str,
    entry: &'a Entry,
) -> Result<Option<&'a FilePin>> {
    if repository.sha != source.revision {
        return Err(mismatch());
    }
    let mut weights_found = false;
    let mut config = None;
    for file in &entry.files {
        let name = match file.role {
            FileRole::Weights => {
                weights_found = true;
                source.weights_name()
            }
            FileRole::PeftConfig | FileRole::NativeConfig => {
                config = Some(file);
                config_name(source, provider)
            }
        };
        if file.path != relative(&source.directory, name)
            || file.resolve_url != source.file_url(name)
        {
            return Err(mismatch());
        }
        let remote = repository
            .siblings
            .iter()
            .find(|item| item.rfilename == file.path)
            .ok_or_else(mismatch)?;
        if remote.size != Some(file.size_bytes)
            || remote
                .lfs
                .as_ref()
                .is_some_and(|lfs| lfs.size != file.size_bytes || lfs.sha256 != file.sha256)
            || (matches!(file.role, FileRole::Weights) && remote.lfs.is_none())
        {
            return Err(mismatch());
        }
    }
    let config_path = relative(&source.directory, config_name(source, provider));
    if config.is_none()
        && repository
            .siblings
            .iter()
            .any(|file| file.rfilename == config_path)
    {
        return Err(mismatch());
    }
    weights_found.then_some(config).ok_or_else(mismatch)
}

/// Match the downloaded bytes before a provider parses or normalizes the configuration.
pub(super) fn check_config(bytes: &[u8], expected: &FilePin) -> Result<()> {
    if bytes.len() as u64 != expected.size_bytes || digest(bytes) != expected.sha256 {
        return Err(mismatch());
    }
    Ok(())
}

pub(super) fn check_adapter(adapter: &Adapter, entry: &Entry) -> Result<()> {
    if adapter.id != entry.app_adapter_id
        || adapter.base.as_deref() != Some(entry.compatibility.family.as_str())
    {
        return Err(mismatch());
    }
    Ok(())
}

#[cfg(test)]
mod tests;
