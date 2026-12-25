//! Adapters the user chooses on this computer. They are copied next to the installed ones, so
//! moving or changing the original does not change a song. Adapters of the user's own trainings
//! come the same way.
use super::{directory, Adapter, Source, CONFIG, MANIFEST, MODEL_FOLDER, STAGING_FOLDER, WEIGHTS};
use crate::{
    error::{message, Error, Result},
    runtime::Transfer,
    state::AppState,
    verification::{ModelVerifier, Verification},
};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tokio_util::sync::CancellationToken;

mod base;
mod candidates;
mod chosen;
mod label;
pub(super) use candidates::discard;
pub(crate) use candidates::{recover, remove_candidates};
use chosen::Chosen;
pub(crate) use label::{Label, Trained};

/// Everything that adds or removes local adapters holds the transfer of this name.
const TRANSFER: (&str, &str) = ("lora", "local");

/// Reserve the local adapters, so nothing is cleaned up while it is being added.
pub(crate) fn reserve(state: &AppState) -> Result<Transfer> {
    state.runtime.transfer(TRANSFER.0, TRANSFER.1)
}

/// Copy `from` and return the running checksum over what was written.
fn copy(from: &Path, to: &Path, cancel: &CancellationToken) -> Result<(u64, Sha256)> {
    let mut source = File::open(from).map_err(|_| message("path_access"))?;
    let mut target = File::create(to)?;
    let (mut hash, mut bytes) = (Sha256::new(), 0);
    let mut buffer = vec![0; 1024 * 1024];
    loop {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let count = source.read(&mut buffer)?;
        if count == 0 {
            target.sync_all()?;
            return Ok((bytes, hash));
        }
        hash.update(&buffer[..count]);
        target.write_all(&buffer[..count])?;
        bytes += count as u64;
    }
}

/// Copy and check the chosen adapter in a folder that is not offered yet.
fn stage(
    models: &Path,
    path: &Path,
    label: Label,
    cancel: &CancellationToken,
) -> Result<(Adapter, tempfile::TempDir)> {
    let chosen = Chosen::open(path)?;
    if label
        .family
        .is_some_and(|family| family != chosen.base.family)
    {
        return Err(message("lora_incompatible"));
    }
    let staging = models.join(STAGING_FOLDER);
    super::checked(&staging, true)?;
    std::fs::create_dir_all(&staging)?;
    let staging = tempfile::tempdir_in(staging)?;
    let weights = staging.path().join(WEIGHTS);
    let (bytes, mut hash) = copy(chosen.weights(), &weights, cancel)?;
    chosen.ensure_unchanged()?;
    let weights_sha256 = format!("{:x}", hash.clone().finalize());
    hash.update(&chosen.config);
    let id = format!("{:x}", hash.finalize());
    chosen.verify(&weights)?;
    chosen.ensure_fits(models, &weights)?;
    std::fs::write(staging.path().join(CONFIG), &chosen.config)?;
    let adapter = Adapter {
        source: Source {
            repository: label.name.as_deref().map_or(chosen.name, chosen::readable),
            revision: id.clone(),
            directory: String::new(),
            weights: None,
            local: true,
        },
        id,
        license: chosen.base.license(),
        base: Some(chosen.base.family),
        base_revision: chosen.base.revision,
        yue_stage: None,
        minimax_stage: None,
        trained: label.trained,
        bytes: bytes + chosen.config.len() as u64,
        weights_sha256,
        config_sha256: super::digest(&chosen.config),
    };
    describe(&adapter, staging.path())?;
    Ok((adapter, staging))
}

fn describe(adapter: &Adapter, folder: &Path) -> Result<()> {
    Ok(std::fs::write(
        folder.join(MANIFEST),
        serde_json::to_vec(adapter)?,
    )?)
}

async fn is_intact(
    adapter: &Adapter,
    folder: &Path,
    verifier: &mut ModelVerifier,
    cancel: &CancellationToken,
) -> Result<bool> {
    for (name, hash) in [
        (CONFIG, &adapter.config_sha256),
        (WEIGHTS, &adapter.weights_sha256),
    ] {
        let file = folder.join(name);
        super::checked(&file, false)?;
        if !file.is_file()
            || verifier.verify(&file, hash, cancel, |_, _| {}).await? == Verification::Invalid
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Content that is already installed keeps its entry. Only a candidate gives way to an adapter
/// that is offered for songs.
async fn add(
    data: &Path,
    models: &Path,
    path: PathBuf,
    label: Label,
    cancel: &CancellationToken,
) -> Result<Adapter> {
    let (folder, token) = (models.to_owned(), cancel.clone());
    let (mut adapter, staging) =
        tokio::task::spawn_blocking(move || stage(&folder, &path, label, &token))
            .await
            .map_err(|_| import_failed())??;
    let target = directory(models, MODEL_FOLDER, &adapter.id)?;
    let mut verifier = ModelVerifier::open(data);
    if let Ok(known) = super::read(models, &adapter.id) {
        let replaces = known.is_candidate() && !adapter.is_candidate();
        if is_intact(&adapter, &target, &mut verifier, cancel).await? {
            if !replaces {
                return Ok(known);
            }
            std::fs::rename(staging.path().join(MANIFEST), target.join(MANIFEST))?;
            return Ok(adapter);
        }
        if adapter.is_candidate() {
            adapter = known;
            describe(&adapter, staging.path())?;
        }
    }
    std::fs::create_dir_all(models.join(MODEL_FOLDER))?;
    if target.exists() {
        let trash = tempfile::tempdir_in(models.join(STAGING_FOLDER))?;
        std::fs::rename(&target, trash.path().join("damaged"))?;
    }
    std::fs::rename(staging.path(), &target)?;
    let outcome = is_intact(&adapter, &target, &mut verifier, cancel).await;
    if let Ok(true) = outcome {
        return Ok(adapter);
    }
    std::fs::remove_dir_all(&target)?;
    outcome.and(Err(message("lora_missing")))
}

fn import_failed() -> Error {
    message("flash_lora_import_failed")
}

/// System errors may name folders of the user, so only their kind is kept, and only in the log.
fn without_paths(error: Error) -> Error {
    match error {
        Error::Message(_) | Error::Cancelled => error,
        Error::Io(error) => {
            tracing::warn!(kind = ?error.kind(), "Could not add a local LoRA");
            import_failed()
        }
        _ => import_failed(),
    }
}

/// Keep the adapter behind `path`. The same content is kept once, a damaged copy is replaced.
pub(crate) async fn import(
    data: &Path,
    models: &Path,
    path: PathBuf,
    label: Label,
    cancel: &CancellationToken,
) -> Result<Adapter> {
    add(data, models, path, label, cancel)
        .await
        .map_err(without_paths)
}

/// Keep an adapter in the models folder of the settings, where the engines find it.
pub(crate) async fn keep(state: &AppState, path: PathBuf, label: Label) -> Result<Adapter> {
    let transfer = reserve(state)?;
    let models = PathBuf::from(state.db.settings()?.models_dir);
    let adapter = import(
        &state.db.root,
        &models,
        path,
        label,
        &transfer.cancellation(),
    )
    .await?;
    if adapter.base.as_deref() != Some(crate::flash::PROVIDER) {
        state.refresh_engine_models();
    }
    Ok(adapter)
}

/// Let the user choose a file or a PEFT folder. No path reaches the interface.
async fn choose(app: AppHandle, title: String, folder: bool) -> Result<Option<PathBuf>> {
    let chosen = tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = app.dialog().file().set_title(title);
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        match folder {
            true => dialog.blocking_pick_folder(),
            false => dialog
                .add_filter("LoRA", &["safetensors"])
                .blocking_pick_file(),
        }
    })
    .await
    .map_err(|_| message("dialog_failed"))?;
    chosen
        .map(|path| path.into_path().map_err(|_| message("path_access")))
        .transpose()
}

/// Add an own LoRA for the model its files name. Gives nothing if none was chosen.
#[tauri::command]
pub(crate) async fn import_lora(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    title: String,
    folder: bool,
) -> Result<Option<Adapter>> {
    let Some(path) = choose(app.clone(), title, folder).await? else {
        return Ok(None);
    };
    let adapter = keep(&state, path, Label::default()).await?;
    let _ = app.emit("models-changed", ());
    Ok(Some(adapter))
}

#[cfg(test)]
mod tests;
