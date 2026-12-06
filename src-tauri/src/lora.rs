use crate::{
    catalog::{self, Selection},
    error::{message, Result},
    verification::ModelVerifier,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub(crate) mod commands;
mod hub;
mod install;
mod tensors;

pub(crate) const MODEL_FOLDER: &str = "loras";
const STAGING_FOLDER: &str = "lora-downloads";
const MANIFEST: &str = "adapter.json";
const CONFIG: &str = "adapter_config.json";
const WEIGHTS: &str = "adapter_model.safetensors";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LoraUse {
    id: String,
    scale: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Source {
    repository: String,
    revision: String,
    directory: String,
}

impl Source {
    fn id(&self) -> String {
        digest(format!("{}\n{}\n{}", self.repository, self.revision, self.directory).as_bytes())
    }

    fn file_url(&self, file: &str) -> String {
        let relative = if self.directory.is_empty() {
            file.to_owned()
        } else {
            format!("{}/{file}", self.directory)
        };
        format!(
            "https://huggingface.co/{}/resolve/{}/{relative}",
            self.repository, self.revision
        )
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Adapter {
    id: String,
    source: Source,
    license: Option<String>,
    base: Option<String>,
    base_revision: Option<String>,
    bytes: u64,
    weights_sha256: String,
    config_sha256: String,
}

impl Adapter {
    fn supports(&self, selection: &Selection) -> bool {
        self.base
            .as_deref()
            .is_some_and(|base| family(selection).as_deref() == Some(base))
    }

    fn verified(&self, directory: &Path, verifier: &ModelVerifier) -> bool {
        [
            (CONFIG, &self.config_sha256),
            (WEIGHTS, &self.weights_sha256),
        ]
        .into_iter()
        .all(|(name, hash)| {
            let file = directory.join(name);
            file.symlink_metadata()
                .is_ok_and(|metadata| metadata.is_file())
                && verifier.is_verified(&file, hash)
        })
    }
}

pub(crate) fn family(selection: &Selection) -> Option<String> {
    if selection.provider != "ace-step" {
        return None;
    }
    catalog::catalog()
        .models
        .into_iter()
        .find(|asset| {
            asset.provider == "ace-step"
                && asset.role == "synthesis"
                && asset.file == selection.synthesis
        })
        .map(|asset| asset.family)
}

#[derive(Serialize)]
pub(crate) struct Installed {
    #[serde(flatten)]
    adapter: Adapter,
    verified: bool,
}

pub(crate) fn installed(models: &Path, verifier: &ModelVerifier) -> Vec<Installed> {
    let root = models.join(MODEL_FOLDER);
    if checked(&root, true).is_err() {
        return Vec::new();
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut adapters: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let id = entry.file_name().into_string().ok()?;
            let adapter = read(models, &id).ok()?;
            Some(Installed {
                verified: adapter.verified(&entry.path(), verifier),
                adapter,
            })
        })
        .collect();
    adapters.sort_by(|left, right| {
        left.adapter
            .source
            .repository
            .cmp(&right.adapter.source.repository)
    });
    adapters
}

fn read(models: &Path, id: &str) -> Result<Adapter> {
    let folder = directory(models, MODEL_FOLDER, id)?;
    let file = folder.join(MANIFEST);
    checked(&file, false)?;
    let adapter: Adapter =
        serde_json::from_slice(&std::fs::read(file).map_err(|_| message("lora_missing"))?)?;
    if adapter.id != id || adapter.source.id() != id {
        return Err(message("lora_missing"));
    }
    Ok(adapter)
}

pub(crate) fn resolve(
    data: &Path,
    models: &Path,
    selection: &Selection,
    requested: &LoraUse,
) -> Result<Adapter> {
    if !requested.scale.is_finite() || !(0.0..=4.0).contains(&requested.scale) {
        return Err(message("lora_scale_invalid"));
    }
    let adapter = read(models, &requested.id)?;
    if !adapter.supports(selection) {
        return Err(message("lora_incompatible"));
    }
    if !adapter.verified(
        &models.join(MODEL_FOLDER).join(&adapter.id),
        &ModelVerifier::open(data),
    ) {
        return Err(message("lora_missing"));
    }
    tensors::verify_ace_dimensions(
        &models.join(MODEL_FOLDER).join(&adapter.id).join(WEIGHTS),
        &models.join(&selection.synthesis),
    )?;
    Ok(adapter)
}

pub(crate) fn saved(
    data: &Path,
    models: &Path,
    selection: &Selection,
    params: &serde_json::Value,
) -> Result<Option<(Adapter, LoraUse)>> {
    if params["lora"].is_null() {
        if [
            params["ace"]["adapter"].as_str(),
            params["adapter"].as_str(),
        ]
        .into_iter()
        .flatten()
        .any(|adapter| !adapter.trim().is_empty())
        {
            return Err(message("lora_missing"));
        }
        return Ok(None);
    }
    let requested = serde_json::from_value(params["lora"].clone())?;
    let adapter = resolve(data, models, selection, &requested)?;
    if serde_json::to_value(&adapter)? != params["lora_adapter"] {
        return Err(message("lora_missing"));
    }
    Ok(Some((adapter, requested)))
}

/// Route a verified immutable adapter to ACE-Step's DiT registry.
pub(crate) fn ace_params(params: &mut serde_json::Value, adapter: Option<(&Adapter, &LoraUse)>) {
    for key in ["adapter", "adapter_scale"] {
        if let Some(top) = params.as_object_mut() {
            top.remove(key);
        }
        if let Some(ace) = params["ace"].as_object_mut() {
            ace.remove(key);
        }
    }
    if let Some((adapter, requested)) = adapter {
        params["ace"]["adapter"] = serde_json::json!(adapter.id);
        params["ace"]["adapter_scale"] = serde_json::json!(requested.scale);
    }
}

fn directory(models: &Path, namespace: &str, id: &str) -> Result<PathBuf> {
    if !models.is_absolute() || !hex(id, 64) {
        return Err(message("lora_invalid_source"));
    }
    let namespace = models.join(namespace);
    checked(&namespace, true)?;
    let folder = namespace.join(id);
    checked(&folder, true)?;
    Ok(folder)
}

fn checked(path: &Path, directory: bool) -> Result<()> {
    match path.symlink_metadata() {
        Ok(metadata) if (directory && metadata.is_dir()) || (!directory && metadata.is_file()) => {
            Ok(())
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        _ => Err(message("lora_invalid_source")),
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}
