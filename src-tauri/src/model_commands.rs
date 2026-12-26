use crate::{
    catalog::{self, Selection},
    error::{message, Error, Result},
    runtime::OperationKind,
    state::AppState,
    verification::ModelVerifier,
};
use serde_json::{json, Value};
use std::{path::Path, sync::Arc};
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub fn model_catalog(state: State<'_, Arc<AppState>>) -> Result<Value> {
    catalog_data(&state)
}

#[tauri::command]
pub fn hugging_face_token_status(
    window: tauri::WebviewWindow,
    state: State<'_, Arc<AppState>>,
) -> Result<bool> {
    if window.label() != "main" {
        return Err(message("hf_token_read_failed"));
    }
    crate::hugging_face_token::configured(&state.db.root)
}

#[tauri::command]
pub fn set_hugging_face_token(
    window: tauri::WebviewWindow,
    state: State<'_, Arc<AppState>>,
    token: Option<String>,
) -> Result<bool> {
    if window.label() != "main" {
        return Err(message("hf_token_write_failed"));
    }
    crate::hugging_face_token::set(&state.db.root, token.as_deref())
}

#[tauri::command]
pub async fn discover_hugging_face_models(
    state: State<'_, Arc<AppState>>,
) -> Result<catalog::hugging_face::Discovery> {
    let current = Selection::from_settings(&state.db.settings()?);
    catalog::hugging_face::discover(&state.db.root, &current).await
}

#[tauri::command]
pub async fn adopt_hugging_face_model(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    pin: catalog::hugging_face::Pin,
    draft: Selection,
) -> Result<Selection> {
    let operation = state.runtime.try_begin(OperationKind::Models)?;
    let settings = state.db.settings()?;
    let selection =
        catalog::hugging_face::adopt(&state.db.root, pin, &draft, settings.expert_mode).await?;
    drop(operation);
    let _ = app.emit("models-changed", ());
    Ok(selection)
}

/// Share catalog discovery between the desktop interface and MCP without starting engines.
pub(crate) fn catalog_data(state: &AppState) -> Result<Value> {
    let settings = state.db.settings()?;
    let root = Path::new(&settings.models_dir);
    let verifier = ModelVerifier::open(&state.db.root);
    let mut catalog = catalog::catalog();
    for profile in &mut catalog.profiles {
        crate::labs::sound_effects::apply(&settings, &profile.selection, &mut profile.capabilities);
    }
    let backend = crate::synthesis_policy::session_policy(
        state.synthesis_probe.cached(),
        &Selection::from_settings(&settings),
        &state.backend_status(),
    )
    .backend;
    let mut result = serde_json::to_value(&catalog)?;
    result["loras"] = json!(crate::lora::installed(root, &verifier));
    result["ace_step_available"] =
        json!(crate::engine::engine_path(&state.ace_resources()).is_file());
    result["ace_step_package"] = json!(crate::engine_packages::package_for(Path::new(
        crate::engine_packages::ACE_ENTRY
    )));
    result["ace_step_update_available"] = json!(crate::engine_packages::update_available(
        &state.db.root,
        Path::new(crate::engine_packages::ACE_ENTRY),
    ));
    result["models"] = Value::Array(
        catalog
            .models
            .iter()
            .map(|model| {
                let mut value = serde_json::to_value(model).expect("model serialization");
                let path = root.join(&model.file);
                value["suggested_steps"] = json!(model
                    .recommended_steps
                    .map(|steps| { crate::synthesis_policy::recommended_steps(backend, steps) }));
                value["verified"] = json!(verifier.is_verified(&path, &model.sha256));
                value["present"] = json!(path.is_file());
                value["partial_bytes"] = json!(root
                    .join(format!("{}.part", model.file))
                    .metadata()
                    .map(|m| m.len())
                    .unwrap_or(0)
                    .min(model.estimated_bytes));
                value
            })
            .collect(),
    );
    result["title_model"] = crate::titles::status(root, &verifier);
    result["vision_model"] =
        json!(crate::vision::model::manifest().status(&settings, &state.resources, &verifier));
    result["selection"] = json!(Selection::from_settings(&settings));
    result["model_profiles"] = json!(settings.model_profiles);
    result["expert_mode"] = json!(settings.expert_mode);
    let hardware = crate::hardware::inspect();
    result["recommended_profiles"] =
        json!(catalog.recommendations_for_build(hardware, &state.resources, &state.db.root));
    result["starter_profiles"] = json!(catalog.starter_profiles(hardware));
    result["profiles"] = Value::Array(
        catalog
            .profiles
            .iter()
            .map(|profile| {
                let mut value = serde_json::to_value(profile).expect("profile serialization");
                let availability =
                    profile.ensure_runtime(&state.resources, &state.db.root, hardware);
                value["engine_installed"] =
                    json!(profile.engine_installed(&state.resources, &state.db.root));
                value["engine_update_available"] =
                    json!(profile.engine_update_available(&state.resources, &state.db.root));
                value["engine_package"] = json!(crate::engine_packages::package_for(
                    &profile.runtime.packaged_entry()
                ));
                value["available"] = json!(availability.is_ok());
                if let Err(error) = &availability {
                    value["unavailable_reason"] = json!(error.to_string());
                    if let Some((field, shortfall)) = memory_shortfall(error) {
                        value[field] = shortfall;
                    }
                }
                if profile.platform(hardware).is_ok() {
                    if let Some(command) = profile
                        .runtime
                        .install_command(&state.resources, &state.db.root)
                    {
                        value["install_command"] = json!(command);
                    }
                }
                value
            })
            .collect(),
    );
    result["hardware"] = json!(hardware);
    result["free_bytes"] = json!(fs2::available_space(root).ok());
    result["models_dir"] = json!(settings.models_dir);
    result["busy"] = json!(state.runtime.is_busy());
    Ok(result)
}

/// Catalog field and values of a RAM or VRAM shortfall, so the UI can name the minimum and
/// the memory of this computer. Unknown VRAM has the available value `null`.
fn memory_shortfall(error: &Error) -> Option<(&'static str, Value)> {
    let (field, required, available) = match *error {
        Error::InsufficientRam {
            required_bytes,
            available_bytes,
        } => ("unavailable_ram", required_bytes, Some(available_bytes)),
        Error::InsufficientVram {
            required_bytes,
            available_bytes,
        } => ("unavailable_vram", required_bytes, available_bytes),
        _ => return None,
    };
    Some((
        field,
        json!({ "required_bytes": required, "available_bytes": available }),
    ))
}

/// Verify/download a complete profile before making it the default. The old profile
/// remains durable on errors, cancellation and shutdown. Queue rows are never rewritten.
#[tauri::command]
pub async fn use_models(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    selection: Selection,
) -> Result<Selection> {
    let transfer = state
        .runtime
        .transfer("models", &serde_json::to_string(&selection)?)?;
    let progress = crate::download::ProgressEvents::new(&app, "model-download-progress");
    let outcome = download_and_activate(&state, &selection, &transfer.cancellation(), |update| {
        progress.report(update);
    })
    .await
    .map(|()| selection);
    drop(progress);
    drop(transfer);
    let _ = app.emit("models-changed", ());
    state.changed(&app);
    outcome
}

/// Cache the selected files in the background and switch profiles when the engine is idle.
pub(crate) async fn download_and_activate(
    state: &AppState,
    selection: &Selection,
    cancel: &tokio_util::sync::CancellationToken,
    progress: impl Fn(crate::download::DownloadProgress) + Sync,
) -> Result<()> {
    let hardware = crate::hardware::inspect();
    let settings = state.db.settings()?;
    catalog::validate_activation(&settings, selection, hardware)?;
    catalog::ensure_runtime(selection, &state.resources, &state.db.root)?;
    catalog::prepare_profile(
        &catalog::catalog(),
        &state.db,
        &settings,
        selection,
        cancel,
        progress,
    )
    .await?;
    let _operation = tokio::select! {
        biased;
        _ = cancel.cancelled() => return Err(Error::Cancelled),
        operation = state.runtime.begin(OperationKind::ModelActivation) => operation?,
    };
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    catalog::activate_cached_profile(&state.db, selection, hardware)?;
    state.stop_engine();
    Ok(())
}

#[tauri::command]
pub async fn verify_imported_models(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    selection: Selection,
) -> Result<()> {
    let operation = state.runtime.try_begin(OperationKind::Models)?;
    let progress = crate::download::ProgressEvents::new(&app, "model-download-progress");
    let outcome = catalog::verify_manual_profile(
        &catalog::catalog(),
        &state.db,
        &selection,
        &operation.cancellation(),
        |update| progress.report(update),
    )
    .await;
    drop(progress);
    drop(operation);
    let _ = app.emit("models-changed", ());
    outcome
}

/// Check an installed model in the background. Neither the selection nor the engine changes.
#[tauri::command]
pub async fn verify_installed_model(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    target: catalog::ModelTarget,
) -> Result<()> {
    let transfer = state.runtime.transfer("models", "verify")?;
    let progress = crate::download::ProgressEvents::new(&app, "model-download-progress");
    let outcome = catalog::verify_installed(
        &catalog::catalog(),
        &state.db,
        &target,
        &transfer.cancellation(),
        |update| progress.report(update),
    )
    .await;
    drop(progress);
    drop(transfer);
    let _ = app.emit("models-changed", ());
    outcome
}

/// Creator drop-down: only activate an already verified local profile, without downloads.
#[tauri::command]
pub fn select_models(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    selection: Selection,
) -> Result<Selection> {
    let operation = state.runtime.try_begin(OperationKind::ModelActivation)?;
    catalog::ensure_runtime(&selection, &state.resources, &state.db.root)?;
    catalog::activate_cached_profile(&state.db, &selection, crate::hardware::inspect())?;
    state.stop_engine();
    drop(operation);
    let _ = app.emit("models-changed", ());
    state.changed(&app);
    Ok(selection)
}

#[tauri::command]
pub fn remove_model(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    target: catalog::ModelTarget,
) -> Result<()> {
    let operation = state.runtime.try_begin(OperationKind::Models)?;
    let outcome = catalog::remove_installed(&state.db, &target, || state.stop_engine());
    drop(operation);
    let _ = app.emit("models-changed", ());
    outcome
}

#[tauri::command]
pub fn cancel_model_download(
    state: State<'_, Arc<AppState>>,
    scope: Option<String>,
    key: Option<String>,
    selection: Option<Selection>,
) {
    let key =
        key.or_else(|| selection.and_then(|selection| serde_json::to_string(&selection).ok()));
    if !state
        .runtime
        .cancel_transfer(Some(scope.as_deref().unwrap_or("models")), key.as_deref())
        && scope.is_none()
    {
        state.runtime.cancel_configuration();
    }
}

/// Shared auxiliary model; installing it never switches the active music profile.
#[tauri::command]
pub async fn download_title_model(state: State<'_, Arc<AppState>>, app: AppHandle) -> Result<()> {
    let transfer = state.runtime.transfer("models", "title")?;
    let settings = state.db.settings()?;
    if !settings.setup_complete {
        return Err(message("Complete the first-run assistant first"));
    }
    let cancel = transfer.cancellation();
    let progress = crate::download::ProgressEvents::new(&app, "model-download-progress");
    let outcome = crate::titles::install(
        &state.db.root,
        Path::new(&settings.models_dir),
        &cancel,
        |update| progress.report(update),
    )
    .await;
    drop(progress);
    drop(transfer);
    let _ = app.emit("models-changed", ());
    outcome
}

/// Report how many managed model files a move to `models_dir` would transfer.
#[tauri::command]
pub async fn preview_models_folder(
    state: State<'_, Arc<AppState>>,
    models_dir: String,
) -> Result<crate::models_folder::Preview> {
    let current = std::path::PathBuf::from(state.db.settings()?.models_dir);
    tauri::async_runtime::spawn_blocking(move || {
        crate::models_folder::preview(&current, Path::new(models_dir.trim()))
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

/// Switch the models folder, optionally moving the managed model files along.
/// The target must be a folder the user picked natively or one the app already uses.
#[tauri::command]
pub async fn change_models_folder(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    request: crate::models_folder::Request,
) -> Result<crate::types::Settings> {
    state
        .folder_grants
        .ensure(&state.db, Path::new(request.models_dir.trim()))?;
    let events = app.clone();
    let settings = crate::models_folder::change(
        state.inner().clone(),
        request,
        crate::sandbox::remember,
        move |progress| {
            let _ = events.emit("models-folder-progress", progress);
        },
    )
    .await?;
    let _ = app.emit("settings-changed", ());
    let _ = app.emit("models-changed", ());
    Ok(settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_lists_image_analysis_as_one_disabled_optional_model() {
        let temp = tempfile::tempdir().unwrap();
        let db = crate::db::Database::open(temp.path()).unwrap();
        let before = Selection::from_settings(&db.settings().unwrap());
        let state = AppState::new(db, temp.path().join("resources"));
        let catalog = catalog_data(&state).unwrap();
        assert_eq!(catalog["selection"], json!(before));
        let vision = &catalog["vision_model"];
        assert_eq!(vision["enabled"], false);
        assert_eq!(vision["verified"], false);
        assert_eq!(vision["present"], false);
        assert_eq!(vision["estimated_bytes"], 1_552_463_168_u64);
        assert_eq!(vision["files"].as_array().unwrap().len(), 2);
        assert!(!temp.path().join("models").exists());
    }

    #[test]
    fn catalog_reports_no_engine_updates_without_installed_packages() {
        let temp = tempfile::tempdir().unwrap();
        let db = crate::db::Database::open(temp.path()).unwrap();
        let state = AppState::new(db, temp.path().join("resources"));
        let catalog = catalog_data(&state).unwrap();
        assert_eq!(catalog["ace_step_update_available"], false);
        assert!(catalog["profiles"]
            .as_array()
            .unwrap()
            .iter()
            .all(|profile| profile["engine_update_available"] == false));
    }

    #[test]
    fn exposes_the_memory_shortfall_of_an_unavailable_profile() {
        let ram = Error::InsufficientRam {
            required_bytes: 64,
            available_bytes: 16,
        };
        let vram = |available_bytes| Error::InsufficientVram {
            required_bytes: 8,
            available_bytes,
        };
        let expected = |field, required: u64, available: Option<u64>| {
            Some((
                field,
                json!({ "required_bytes": required, "available_bytes": available }),
            ))
        };

        assert_eq!(
            memory_shortfall(&ram),
            expected("unavailable_ram", 64, Some(16))
        );
        assert_eq!(
            memory_shortfall(&vram(Some(6))),
            expected("unavailable_vram", 8, Some(6))
        );
        assert_eq!(
            memory_shortfall(&vram(None)),
            expected("unavailable_vram", 8, None)
        );
        assert_eq!(memory_shortfall(&message("other")), None);
    }
}
