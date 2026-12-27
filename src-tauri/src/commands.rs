use crate::{
    configuration::SettingsPatch,
    error::{message, Result},
    runtime::OperationKind,
    state::AppState,
    types::{GenerateRequest, Settings, Song, SongFilter, SongPage},
};
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Arc};
use tauri::{AppHandle, Emitter, Manager, State};

type Desktop<'a> = State<'a, Arc<AppState>>;

#[tauri::command]
pub async fn get_generation_form_preferences(
    state: Desktop<'_>,
) -> Result<crate::form_preferences::GenerationFormPreferences> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let selection = crate::catalog::Selection::from_settings(&state.db.settings()?);
        let defaults = state
            .synthesis_probe
            .session_policy(&state.ace_resources(), &selection, false, || {
                state.backend_status()
            })
            .defaults;
        state
            .db
            .generation_form_preferences_with_defaults(&defaults)
    })
    .await
    .map_err(|e| message(e.to_string()))?
}

#[tauri::command]
pub async fn generation_policy(
    state: Desktop<'_>,
    selection: Option<crate::catalog::Selection>,
    refresh: bool,
) -> Result<crate::synthesis_policy::Policy> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let settings = state.db.settings()?;
        let selection = selection.unwrap_or(crate::catalog::Selection::from_settings(&settings));
        crate::admission::generation_policy(&state, &settings, &selection, refresh)
    })
    .await
    .map_err(|e| message(e.to_string()))?
}

#[tauri::command]
pub fn save_generation_form_preferences(
    state: Desktop<'_>,
    values: crate::form_preferences::GenerationFormPreferences,
) -> Result<()> {
    state.db.save_generation_form_preferences(&values)
}

#[tauri::command]
pub async fn bootstrap<R: tauri::Runtime>(
    startup: State<'_, crate::startup::Startup>,
    app: AppHandle<R>,
    attempt: u64,
) -> Result<Value> {
    let state = startup.prepare(&app, attempt).await?;
    // Reloads only read the current configuration and must not wait for an active song.
    let _operation = if startup.is_ready() {
        None
    } else {
        Some(state.runtime.begin(OperationKind::Startup).await?)
    };
    startup.ensure_current(attempt)?;
    let started = std::time::Instant::now();
    startup.report(&app, attempt, "hardware", None);
    let hardware = tauri::async_runtime::spawn_blocking(crate::hardware::inspect)
        .await
        .map_err(|e| message(e.to_string()))?;
    tracing::info!(
        elapsed_ms = started.elapsed().as_millis(),
        "Startup hardware check finished"
    );
    startup.ensure_current(attempt)?;
    startup.report(&app, attempt, "settings", None);
    let settings = state.db.settings()?;
    let needs_setup = !settings.setup_complete;
    if !needs_setup {
        app.asset_protocol_scope()
            .allow_directory(&settings.songs_dir, false)
            .map_err(|e| message(e.to_string()))?;
    }
    if _operation.is_some() {
        state.restore_setup()?;
    }
    tracing::info!(
        elapsed_ms = started.elapsed().as_millis(),
        needs_setup,
        "Startup setup check finished"
    );
    startup.ensure_current(attempt)?;
    startup.report(&app, attempt, "interface", None);
    let optional_engines = crate::engine_packages::managed() || crate::labs::offered();
    Ok(
        json!({"needs_setup":needs_setup,"optional_engines":optional_engines,"recommended_profiles":crate::catalog::catalog().recommended_profiles(hardware),"starter_profiles":crate::catalog::catalog().starter_profiles(hardware),"settings":settings,"hardware":hardware,"manifest":crate::manifest::manifest(),"title_model":crate::titles::manifest().model,"error":null,"version":env!("CARGO_PKG_VERSION"),"data_dir":state.db.root,
            "installed_build": { "version": crate::updates::installed_version(), "stream": crate::updates::bundled_stream() }
        }),
    )
}

#[tauri::command]
pub async fn setup_models(
    state: Desktop<'_>,
    app: AppHandle,
    request: crate::setup::SetupRequest,
) -> Result<Value> {
    ensure_setup_folders(&state, &request)?;
    let progress = crate::download::ProgressEvents::new(&app, "setup-progress");
    let result = crate::setup::configure(
        state.inner().clone(),
        request,
        |update| progress.report(update),
        |stage| {
            progress.clear();
            let _ = app.emit("setup-stage", stage);
        },
        |songs| authorize_songs(&app, &state, songs),
    )
    .await?;
    state.changed(&app);
    Ok(result)
}

#[tauri::command]
pub async fn setup_library(
    state: Desktop<'_>,
    app: AppHandle,
    request: crate::setup::SetupRequest,
) -> Result<Value> {
    ensure_setup_folders(&state, &request)?;
    let result = crate::setup::configure_library(state.inner().clone(), request, |songs| {
        authorize_songs(&app, &state, songs)
    })
    .await?;
    state.changed(&app);
    Ok(result)
}

#[tauri::command]
pub fn setup_estimate(state: Desktop<'_>, request: crate::setup::SetupRequest) -> Result<Value> {
    crate::setup::validate_selection(&request, &state.db.settings()?, crate::hardware::inspect())?;
    let models = crate::setup::plan(&request)?;
    let (root, _) = crate::paths::setup_folders(&request.models_dir, &request.songs_dir)?;
    ensure_setup_folders(&state, &request)?;
    let ancestor = crate::paths::folder_ancestor(&root)?;
    let model_bytes: u64 = models
        .iter()
        .filter(|(m, _)| !root.join(&m.file).is_file())
        .map(|(m, _)| {
            m.estimated_bytes.saturating_sub(
                root.join(format!("{}.part", m.file))
                    .metadata()
                    .map(|m| m.len())
                    .unwrap_or(0),
            )
        })
        .sum();
    let engine_bytes = crate::engine_packages::ace_download_bytes(&state.resources, &state.db.root);
    Ok(
        json!({"missing_bytes":model_bytes,"engine_bytes":engine_bytes,"free_bytes":fs2::available_space(ancestor).map_err(|_| message("path_access"))?}),
    )
}

#[tauri::command]
pub fn cancel_setup(state: Desktop<'_>) {
    state.runtime.cancel_configuration();
}

#[tauri::command]
pub async fn cuda_status(state: Desktop<'_>) -> Result<crate::cuda_runtime::Status> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::cuda_runtime::inspect(&state.db.root, &state.ace_resources())
    })
    .await
    .map_err(|e| message(e.to_string()))
}

#[tauri::command]
pub async fn install_cuda_runtime(
    state: Desktop<'_>,
    app: AppHandle,
) -> Result<crate::cuda_runtime::Status> {
    let transfer = state.runtime.transfer("engines", "cuda")?;
    let state = state.inner().clone();
    // This task retains admission even if the frontend drops its invocation.
    tokio::spawn(async move {
        let checking = state.clone();
        let status = tauri::async_runtime::spawn_blocking(move || {
            crate::cuda_runtime::inspect(&checking.db.root, &checking.ace_resources())
        })
        .await
        .map_err(|e| message(e.to_string()))?;
        if status.state != "runtime_missing" {
            return Ok(status);
        }
        let progress = crate::download::ProgressEvents::new(&app, "cuda-progress");
        crate::cuda_runtime::install(
            &state,
            transfer.cancellation(),
            |update| progress.report(update),
            |stage| {
                let _ = app.emit("cuda-stage", stage);
            },
        )
        .await?;
        drop(progress);
        let _ = app.emit("cuda-stage", "checking");
        let result = tauri::async_runtime::spawn_blocking(move || {
            let resources = state.ace_resources();
            let status = crate::cuda_runtime::inspect(&state.db.root, &resources);
            state.synthesis_probe.inspect(&resources, true);
            status
        })
        .await
        .map_err(|e| message(e.to_string()))?;
        drop(transfer);
        Ok(result)
    })
    .await
    .map_err(|e| message(e.to_string()))?
}

#[tauri::command]
pub async fn preview_import(
    state: Desktop<'_>,
    request: crate::import::ImportRequest,
) -> Result<crate::import::ImportPreview> {
    let operation = state.runtime.try_begin(OperationKind::Import)?;
    let db = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = operation;
        crate::import::preview(&db, &request)
    })
    .await
    .map_err(|e| message(e.to_string()))?
}

#[tauri::command]
pub async fn preview_library_move(
    state: Desktop<'_>,
    songs_dir: String,
) -> Result<crate::import::ImportPreview> {
    let operation = state.runtime.try_begin(OperationKind::Settings)?;
    let db = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = operation;
        crate::import::preview_move(&db, &songs_dir)
    })
    .await
    .map_err(|e| message(e.to_string()))?
}

#[tauri::command]
pub async fn import_library(
    state: Desktop<'_>,
    app: AppHandle,
    request: crate::import::ImportRequest,
) -> Result<crate::import::ImportResult> {
    let operation = state.runtime.try_begin(OperationKind::Import)?;
    let importing = state.inner().clone();
    let events = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        crate::import::import_library_authorized(
            &importing.db,
            &request,
            &operation.cancellation(),
            |songs| authorize_songs(&events, &importing, songs),
            |progress| {
                let _ = events.emit("import-progress", progress);
            },
        )
    })
    .await
    .map_err(|e| message(e.to_string()))??;
    let _ = app.emit("settings-changed", ());
    state.changed(&app);
    Ok(result)
}

#[tauri::command]
pub fn list_songs(state: Desktop<'_>, filter: SongFilter) -> Result<Vec<Song>> {
    state.db.songs(&filter)
}

#[tauri::command]
pub async fn list_song_page(
    state: Desktop<'_>,
    filter: SongFilter,
    offset: u32,
    limit: u32,
) -> Result<SongPage> {
    let db = state.db.clone();
    tauri::async_runtime::spawn_blocking(move || db.song_page(&filter, offset, limit))
        .await
        .map_err(|error| message(error.to_string()))?
}

#[tauri::command]
pub fn get_song(state: Desktop<'_>, id: String) -> Result<Song> {
    state.db.song(&id)
}

#[tauri::command]
pub async fn read_song_audio(
    state: Desktop<'_>,
    id: String,
    master: bool,
) -> Result<tauri::ipc::Response> {
    let db = state.db.clone();
    let bytes = tauri::async_runtime::spawn_blocking(move || db.read_song_audio(&id, master))
        .await
        .map_err(|error| message(error.to_string()))??;
    // Prefer binary transport; the frontend also handles Tauri's postMessage fallback.
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
pub async fn generate(
    state: Desktop<'_>,
    app: AppHandle,
    request: GenerateRequest,
) -> Result<Value> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let ids = crate::admission::generate(&state, request)?;
        state.changed(&app);
        Ok(json!({"ids":ids}))
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

#[tauri::command]
pub async fn patch_song(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
    patch: Value,
) -> Result<Song> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        state.db.patch(&id, &patch)?;
        state.changed(&app);
        state.db.song(&id)
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

#[tauri::command]
pub fn cancel_song(state: Desktop<'_>, app: AppHandle, id: String) -> Result<bool> {
    let cancelled = state
        .runtime
        .cancel_song(&id, || state.db.cancel_song(&id))?;
    state.changed(&app);
    Ok(cancelled)
}

#[tauri::command]
pub async fn delete_song(state: Desktop<'_>, app: AppHandle, id: String) -> Result<()> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        state
            .runtime
            .update_preferences(|| state.db.delete_song(&id))?;
        state.changed(&app);
        Ok(())
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

#[tauri::command]
pub fn retry_song(state: Desktop<'_>, app: AppHandle, id: String) -> Result<Song> {
    crate::admission::retry(&state, &id)?;
    state.changed(&app);
    state.db.song(&id)
}

#[tauri::command]
pub fn list_folders(state: Desktop<'_>) -> Result<Value> {
    state.db.folders()
}

#[tauri::command]
pub fn save_folder(
    state: Desktop<'_>,
    app: AppHandle,
    id: Option<String>,
    name: String,
) -> Result<Value> {
    let folder = state.db.folder_save(id.as_deref(), &name)?;
    state.changed(&app);
    Ok(folder)
}

#[tauri::command]
pub fn delete_folder(state: Desktop<'_>, app: AppHandle, id: String) -> Result<()> {
    state.db.folder_delete(&id)?;
    state.changed(&app);
    Ok(())
}

#[tauri::command]
pub async fn queue(state: Desktop<'_>) -> Result<Value> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut queue = state.db.queue()?;
        queue["active"] = json!(state.runtime.has_active_work());
        queue["progress"] = json!(state.runtime.progress());
        Ok(queue)
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

#[tauri::command]
pub async fn work_queue(state: Desktop<'_>) -> Result<Value> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut jobs = state.db.active_work()?;
        let (progress, stem) = state.runtime.work_progress();
        if let Some((id, title)) = stem {
            jobs.insert(0, json!({"id": id, "title": title, "caption": title, "status": "running", "kind": "stem_generation"}));
        }
        Ok(json!({
            "jobs": jobs,
            "progress": progress,
            "downloads": crate::download::queue::list(),
            "download_limit": crate::download::queue::LIMIT,
        }))
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

#[tauri::command]
pub fn completed_work(state: Desktop<'_>, offset: u32) -> Result<Value> {
    state.db.completed_work(offset)
}

#[tauri::command]
pub fn cancel_download(id: String) {
    crate::download::queue::cancel(&id);
}

/// Opens the configured song folder in the system file manager.
#[tauri::command]
pub fn open_songs_folder(state: Desktop<'_>, app: AppHandle) -> Result<()> {
    use tauri_plugin_opener::OpenerExt;
    let dir = PathBuf::from(state.db.settings()?.songs_dir);
    if !dir.is_dir() {
        return Err(message(format!("Song folder not found: {}", dir.display())));
    }
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|error| message(error.to_string()))
}

#[tauri::command]
pub fn get_settings(state: Desktop<'_>) -> Result<Value> {
    let settings = state.db.settings()?;
    let mut result = serde_json::to_value(&settings)?;
    result["songs_dir_default"] = json!(state.db.root.join("songs"));
    result["media_dir_default"] = json!(state.db.root);
    result["models_dir_default"] = json!(state.db.root.join("models"));
    let formats = crate::audio_export::available(&state.resources);
    result["mp3_available"] = json!(formats.contains(&crate::audio_export::AudioFormat::Mp3));
    result["export_formats"] = json!(formats);
    let hardware = crate::hardware::inspect();
    result["cpu_only"] = json!(hardware.cpu_only);
    result["cover_art_supported"] = json!(crate::cover_art::supported());
    result["cover_art_installed"] = json!(crate::cover_art::installed(
        &state.db.root,
        &state.resources
    ));
    result["recommended_profiles"] = json!(crate::catalog::catalog().recommendations_for_build(
        hardware,
        &state.resources,
        &state.db.root
    ));
    result["starter_profiles"] = json!(crate::catalog::catalog().starter_profiles(hardware));
    result["dit_xl_available"] = json!(PathBuf::from(settings.models_dir)
        .join("acestep-v15-xl-sft-Q8_0.gguf")
        .is_file());
    Ok(result)
}

#[tauri::command]
pub async fn save_settings(
    state: Desktop<'_>,
    app: AppHandle,
    values: SettingsPatch,
) -> Result<Settings> {
    state
        .folder_grants
        .ensure_field(&state.db, values.models_dir.as_deref())?;
    let events = app.clone();
    let settings = crate::configuration::save_with_progress(
        state.inner().clone(),
        values,
        |songs| authorize_songs(&app, &state, songs),
        move |progress| {
            let _ = events.emit("import-progress", progress);
        },
    )
    .await?;
    let _ = app.emit("settings-changed", ());
    state.changed(&app);
    Ok(settings)
}

/// Reject setup folders the user neither picked in a native dialog nor already uses.
fn ensure_setup_folders(state: &AppState, request: &crate::setup::SetupRequest) -> Result<()> {
    for folder in [&request.models_dir, &request.songs_dir] {
        state
            .folder_grants
            .ensure(&state.db, std::path::Path::new(folder.trim()))?;
    }
    Ok(())
}

/// Expose a song folder to the asset protocol once its origin is confirmed.
fn authorize_songs(app: &AppHandle, state: &AppState, songs: &std::path::Path) -> Result<()> {
    state.folder_grants.ensure(&state.db, songs)?;
    crate::sandbox::remember(songs)?;
    app.asset_protocol_scope()
        .allow_directory(songs, false)
        .map_err(|e| message(e.to_string()))
}

/// Shared by the studio and phone access.
pub(crate) async fn analyze_audio(
    state: &AppState,
    data: Vec<u8>,
    filename: String,
    selection: Option<crate::catalog::Selection>,
) -> Result<Value> {
    if data.len() > crate::audio_import::MAX_AUDIO_BYTES {
        return Err(message("audio_size"));
    }
    crate::analysis_format::ensure_supported(&filename)?;
    let operation = state.runtime.try_begin(OperationKind::Analysis)?;
    if !state.runtime.is_ready() {
        return Err(message("Complete model setup first"));
    }
    let settings = crate::admission::analysis_settings(state, selection)?;
    let cancel = operation.cancellation();
    let (data, filename) = tauri::async_runtime::spawn_blocking(move || {
        crate::analysis_format::engine_input(data, filename)
    })
    .await
    .map_err(|_| message("audio_read"))??;
    let engine = state.start_engine(&operation, &settings).await?;
    let _awake = crate::power::KeepAwake::new();
    engine
        .analyze(
            data,
            filename,
            &crate::catalog::Selection::from_settings(&settings),
            &cancel,
        )
        .await
}

#[tauri::command]
pub async fn health(state: Desktop<'_>) -> Result<Value> {
    Ok(state.health().await)
}

/// Exports to a destination the user picks in a native save dialog; `false` means cancelled.
#[tauri::command]
pub async fn export_file(
    state: Desktop<'_>,
    app: AppHandle,
    request: crate::exports::ExportRequest,
) -> Result<bool> {
    let fallback = crate::paths::export_fallback(&app)?;
    crate::exports::export_with_dialog(
        state.db.clone(),
        state.resources.clone(),
        request,
        &fallback,
        state.runtime.cancellation(),
        move |dialog| dialog.show(&app),
    )
    .await
}

#[tauri::command]
pub async fn check_update(
    _app: AppHandle,
    state: Desktop<'_>,
    stream: Option<crate::types::UpdateStream>,
) -> Result<Value> {
    let stream = match stream {
        Some(stream) => stream,
        None => state.db.settings()?.update_stream,
    };
    #[cfg(target_os = "macos")]
    if crate::updates::macos::check(&_app, stream).await? {
        return Ok(
            json!({"native": true, "available": false, "current": crate::updates::installed_version()}),
        );
    }
    crate::updates::check(stream).await
}

#[tauri::command]
pub fn exit_app(app: AppHandle) {
    if let Some(state) = app.try_state::<Arc<AppState>>() {
        state.begin_shutdown();
    }
    app.exit(0);
}
