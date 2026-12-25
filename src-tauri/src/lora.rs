use crate::{
    catalog::{self as model_catalog, Selection},
    error::{message, Result},
    verification::ModelVerifier,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

mod catalog;
pub(crate) mod commands;
#[cfg(test)]
pub(crate) mod fixtures;
mod flash;
mod gguf_weights;
mod heartmula;
mod hub;
mod install;
pub(crate) mod local;
mod minimax;
pub(crate) use minimax::model as minimax_model;
mod musicgen;
mod stable_audio;
mod tensors;
mod yue2;

pub(crate) const MODEL_FOLDER: &str = "loras";
const STAGING_FOLDER: &str = "lora-downloads";
const MANIFEST: &str = "adapter.json";
const CONFIG: &str = "adapter_config.json";
const WEIGHTS: &str = "adapter_model.safetensors";
const DIFFRHYTHM2_CHECKPOINT: &str = "diffrhythm2/model.safetensors";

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    weights: Option<String>,
    /// Chosen on this computer: `repository` is its name and `revision` the checksum of the
    /// weights and their configuration.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    local: bool,
}

/// Strengths travel through JSON and an engine's single precision, so they are compared there.
impl PartialEq for LoraUse {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.scale as f32 == other.scale as f32
    }
}

impl LoraUse {
    pub(crate) fn new(id: String, scale: f64) -> Self {
        Self { id, scale }
    }

    pub(crate) fn scale(&self) -> f64 {
        self.scale
    }
}

impl Source {
    /// Files of the user have no repository to name them, so their content does.
    fn id(&self) -> String {
        if self.local {
            return self.revision.clone();
        }
        let mut identity = format!("{}\n{}\n{}", self.repository, self.revision, self.directory);
        if let Some(weights) = &self.weights {
            identity.push('\n');
            identity.push_str(weights);
        }
        digest(identity.as_bytes())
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

    fn weights_name(&self) -> &str {
        self.weights.as_deref().unwrap_or(WEIGHTS)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Adapter {
    id: String,
    source: Source,
    license: Option<String>,
    base: Option<String>,
    base_revision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    yue_stage: Option<yue2::Stage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    minimax_stage: Option<minimax::Stage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    trained: Option<local::Trained>,
    bytes: u64,
    weights_sha256: String,
    config_sha256: String,
}

impl Adapter {
    /// The checksum of a local adapter covers its content, also after it was added once more
    /// under another name.
    fn is_recorded(&self, saved: &serde_json::Value) -> Result<bool> {
        Ok(match self.source.local {
            true => saved["id"] == self.id.as_str(),
            false => serde_json::to_value(self)? == *saved,
        })
    }

    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn weights(&self, models: &Path) -> PathBuf {
        models.join(MODEL_FOLDER).join(&self.id).join(WEIGHTS)
    }

    fn supports(&self, selection: &Selection) -> bool {
        self.base
            .as_deref()
            .is_some_and(|base| family(selection).as_deref() == Some(base))
            && (selection.provider != "diffrhythm2"
                || diffrhythm2_revision_matches(self.base_revision.as_deref()))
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

fn diffrhythm2_revision_matches(revision: Option<&str>) -> bool {
    revision.is_none_or(|revision| {
        model_catalog::catalog()
            .models
            .into_iter()
            .find(|asset| asset.provider == "diffrhythm2" && asset.file == DIFFRHYTHM2_CHECKPOINT)
            .and_then(|asset| asset.source)
            .is_some_and(|source| source.revision == revision)
    })
}

pub(crate) fn family(selection: &Selection) -> Option<String> {
    if selection.provider == crate::flash::PROVIDER {
        return Some(crate::flash::PROVIDER.into());
    }
    if selection.provider == "diffrhythm2" && selection.synthesis == DIFFRHYTHM2_CHECKPOINT {
        return Some("diffrhythm2".into());
    }
    if selection.provider == "audiocraft" && selection.synthesis == "musicgen-small" {
        return Some(selection.synthesis.clone());
    }
    if selection.provider == minimax::PROVIDER && selection.synthesis == "q4-0-q8-0-q4-0" {
        return Some(minimax::FAMILY.into());
    }
    if uses_gguf_weights(&selection.provider) {
        return gguf_weights::checkpoint(selection).map(|(family, _)| family);
    }
    if selection.provider == "yue2" {
        return model_catalog::required(selection)
            .ok()?
            .into_iter()
            .find(|asset| asset.role == "weights")
            .map(|asset| asset.family);
    }
    if selection.provider != "ace-step" {
        return None;
    }
    model_catalog::catalog()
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

/// The adapters that are offered for songs.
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
            let adapter = read(models, &id)
                .ok()
                .filter(|adapter| !adapter.is_candidate())?;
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
    if selection.provider == crate::flash::PROVIDER {
        flash::ensure_scale(requested.scale)?;
    }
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
    let weights = adapter.weights(models);
    if selection.provider == crate::flash::PROVIDER {
        let config = std::fs::read(weights.with_file_name(CONFIG))?;
        flash::verify(&weights, &serde_json::from_slice(&config)?)?;
    } else if selection.provider == "yue2" {
        let base = model_catalog::required(selection)?
            .into_iter()
            .find(|asset| asset.role == "weights")
            .ok_or_else(|| message("lora_incompatible"))?;
        yue2::verify_dimensions(&weights, &models.join(base.file), adapter.yue_stage)?;
    } else if selection.provider == "diffrhythm2" {
        tensors::verify_pytorch_dimensions(
            &weights,
            &models.join(&selection.synthesis),
            "transformer.",
        )?;
    } else if selection.provider == "audiocraft" {
        musicgen::verify_dimensions(&weights)?;
    } else if selection.provider == minimax::PROVIDER {
        let stage = adapter
            .minimax_stage
            .ok_or_else(|| message("lora_incompatible"))?;
        let folder = models.join(MODEL_FOLDER).join(&adapter.id);
        let config = serde_json::from_slice(&std::fs::read(folder.join(CONFIG))?)?;
        let checkpoint = models.join(minimax::MODEL_DIRECTORY).join(stage.file());
        minimax::weights(&weights, &config, stage)?.bind(&std::fs::File::open(checkpoint)?)?;
    } else if uses_gguf_weights(&selection.provider) {
        let (family, base) =
            gguf_weights::checkpoint(selection).ok_or_else(|| message("lora_incompatible"))?;
        let folder = models.join(MODEL_FOLDER).join(&adapter.id);
        let config = serde_json::from_slice(&std::fs::read(folder.join(CONFIG))?)?;
        gguf_adapter_weights(&selection.provider, &weights, &config, &family)?
            .bind(&std::fs::File::open(models.join(base))?)?;
    } else {
        tensors::verify_ace_dimensions(&weights, &models.join(&selection.synthesis))?;
    }
    Ok(adapter)
}

fn uses_gguf_weights(provider: &str) -> bool {
    matches!(provider, stable_audio::PROVIDER | heartmula::PROVIDER)
}

fn gguf_adapter_weights(
    provider: &str,
    path: &Path,
    config: &serde_json::Value,
    family: &str,
) -> Result<gguf_weights::Weights> {
    match provider {
        stable_audio::PROVIDER => stable_audio::weights(path, config, family),
        heartmula::PROVIDER => heartmula::weights(path, config, family),
        _ => Err(message("lora_incompatible")),
    }
}

pub(crate) async fn gguf_model(
    data: &Path,
    models: &Path,
    selection: &Selection,
    params: &serde_json::Value,
    cancel: &tokio_util::sync::CancellationToken,
) -> Result<Option<(tempfile::TempDir, PathBuf)>> {
    let Some((adapter, requested)) = saved(data, models, selection, params)? else {
        return Ok(None);
    };
    if requested.scale == 0.0 {
        return Ok(None);
    }
    let Some((family, base)) = gguf_weights::checkpoint(selection) else {
        return Err(message("lora_incompatible"));
    };
    let folder = models.join(MODEL_FOLDER).join(&adapter.id);
    let base = models.join(base);
    let data = data.to_owned();
    let provider = selection.provider.clone();
    let cancel = cancel.clone();
    let result = tokio::task::spawn_blocking(move || {
        let config = serde_json::from_slice(&std::fs::read(folder.join(CONFIG))?)?;
        let weights = gguf_adapter_weights(&provider, &folder.join(WEIGHTS), &config, &family)?;
        gguf_weights::merge::apply(&base, &data, weights, requested.scale as f32, &cancel)
    })
    .await
    .map_err(|error| message(error.to_string()))??;
    Ok(Some(result))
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
    if !adapter.is_recorded(&params["lora_adapter"])? {
        return Err(message("lora_missing"));
    }
    Ok(Some((adapter, requested)))
}

/// Put the adapter a request asks for into its parameters, as it is installed now.
pub(crate) fn store(
    data: &Path,
    models: &Path,
    selection: &Selection,
    params: &mut serde_json::Value,
    requested: &LoraUse,
) -> Result<Adapter> {
    let adapter = resolve(data, models, selection, requested)?;
    params["lora"] = serde_json::to_value(requested)?;
    params["lora_adapter"] = serde_json::to_value(&adapter)?;
    Ok(adapter)
}

pub(crate) fn store_nar(
    data: &Path,
    models: &Path,
    selection: &Selection,
    params: &mut serde_json::Value,
    requested: &LoraUse,
) -> Result<()> {
    if selection.provider != "yue2" || params["lora_adapter"]["yue_stage"] != "ar" {
        return Err(message("lora_incompatible"));
    }
    let adapter = resolve(data, models, selection, requested)?;
    if adapter.yue_stage != Some(yue2::Stage::Nar) {
        return Err(message("lora_incompatible"));
    }
    params["yue2_nar_lora_adapter"] = serde_json::to_value(adapter)?;
    Ok(())
}

pub(crate) fn yue_adapters(
    data: &Path,
    models: &Path,
    selection: &Selection,
    params: &serde_json::Value,
) -> Result<Vec<serde_json::Value>> {
    if params["lora"].is_null() && params["yue2_nar_lora"].is_null() {
        return Ok(Vec::new());
    }
    let mut adapters = Vec::new();
    if let Some((adapter, requested)) = saved(data, models, selection, params)? {
        adapters.push(yue_adapter(&adapter, &requested));
    }
    if !params["yue2_nar_lora"].is_null() {
        let requested: LoraUse = serde_json::from_value(params["yue2_nar_lora"].clone())?;
        let mut current = serde_json::json!({"lora_adapter": params["lora_adapter"]});
        store_nar(data, models, selection, &mut current, &requested)?;
        if current["yue2_nar_lora_adapter"] != params["yue2_nar_lora_adapter"] {
            return Err(message("lora_missing"));
        }
        adapters.push(serde_json::json!({"name": requested.id, "scale": requested.scale}));
    }
    Ok(adapters)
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

fn yue_adapter(adapter: &Adapter, requested: &LoraUse) -> serde_json::Value {
    serde_json::json!({"name": adapter.id, "scale": requested.scale})
}

pub(crate) fn python_arguments(
    models: &Path,
    adapter: &Adapter,
    requested: &LoraUse,
) -> [String; 3] {
    [
        "--lora-dir".into(),
        models
            .join(MODEL_FOLDER)
            .join(&adapter.id)
            .to_string_lossy()
            .into_owned(),
        format!("--lora-strength={}", requested.scale),
    ]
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

#[cfg(all(test, unix))]
mod trained_tests;
