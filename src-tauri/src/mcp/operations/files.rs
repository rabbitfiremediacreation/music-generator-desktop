use super::{authorize, string, tasks, value};
use crate::{
    audio_export::AudioFormat,
    error::{message, Error, Result},
    runtime::OperationKind,
    state::AppState,
};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use tauri::{AppHandle, Emitter};

mod export_target;
pub(super) use export_target::preview_directory;

pub(super) fn suggest_music<R: tauri::Runtime>(
    state: &AppState,
    app: &AppHandle<R>,
    args: Value,
) -> Result<Value> {
    let analysis = crate::vision::Analysis::begin(state, serde_json::from_value(args)?)?;
    let task = tasks::for_app(app).begin("suggest_music_from_images", analysis.cancellation())?;
    let accepted = task.accepted();
    task.spawn(async move { analysis.run().await });
    Ok(accepted)
}

pub(super) fn analyze<R: tauri::Runtime>(
    state: Arc<AppState>,
    app: &AppHandle<R>,
    args: Value,
) -> Result<Value> {
    let path = absolute(string(&args, "path")?)?;
    crate::analysis_format::ensure_supported(&path.to_string_lossy())?;
    let selection = args
        .get("selection")
        .cloned()
        .map(serde_json::from_value)
        .transpose()?;
    let operation = state.runtime.try_begin(OperationKind::Analysis)?;
    if !state.runtime.is_ready() {
        return Err(message("Complete model setup first"));
    }
    let settings = crate::admission::analysis_settings(&state, selection)?;
    let cancel = operation.cancellation();
    let task = tasks::for_app(app).begin("analyze_audio", cancel.clone())?;
    let result = task.accepted();
    let progress = task.clone();
    task.spawn(async move {
        let _operation = operation;
        progress.progress(json!({"phase":"reading"}));
        let (data, filename) = tauri::async_runtime::spawn_blocking(move || {
            let audio = crate::audio_import::read_analysis_selection(&path)?;
            crate::analysis_format::engine_input(audio.data, audio.name)
        })
        .await
        .map_err(|error| message(error.to_string()))??;
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        progress.progress(json!({"phase":"analyzing"}));
        let engine = state.start_engine(&_operation, &settings).await?;
        let _awake = crate::power::KeepAwake::new();
        engine
            .analyze(
                data,
                filename,
                &crate::catalog::Selection::from_settings(&settings),
                &cancel,
            )
            .await
    });
    Ok(result)
}

pub(super) fn export<R: tauri::Runtime>(
    state: Arc<AppState>,
    app: &AppHandle<R>,
    args: Value,
) -> Result<Value> {
    let operation = state.runtime.try_begin(OperationKind::Export)?;
    let kind = string(&args, "kind")?.to_string();
    let id = args["id"].as_str().map(str::to_string);
    let folder = args["folder"].as_str().map(str::to_string);
    if kind != "zip" && id.is_none() {
        return Err(message("Individual exports require a song id"));
    }
    let destination = absolute(string(&args, "destination")?)?;
    let overwrite = args["overwrite"].as_bool().unwrap_or(false);
    let format = requested_format(&state, &kind, &args)?;
    let target = export_target::Target::new(
        &state,
        export_target::Request {
            kind: &kind,
            id: id.as_deref(),
            format,
        },
        &destination,
        overwrite,
    )?;
    let cancel = operation.cancellation();
    let task = tasks::for_app(app).begin("export_file", cancel.clone())?;
    let result = task.accepted();
    let progress = task.clone();
    task.spawn(async move {
        let _operation = operation;
        progress.progress(json!({"phase":"exporting"}));
        crate::exports::export_contents(
            state.db.clone(),
            state.resources.clone(),
            crate::exports::ExportSelection::parse(&kind, format)?,
            id,
            folder,
            target.path().into(),
            cancel.clone(),
        )
        .await?;
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        target.commit()?;
        if let Some(parent) = destination.parent() {
            if let Err(error) = state.db.remember_export_directory(parent) {
                tracing::warn!(%error,"Could not remember MCP export directory");
            }
        }
        Ok(json!({"path":destination,"bytes":std::fs::metadata(&destination)?.len()}))
    });
    Ok(result)
}

/// Resolve an optional per-call audio format; omitting it keeps the studio export preference.
fn requested_format(state: &AppState, kind: &str, args: &Value) -> Result<Option<AudioFormat>> {
    let Some(value) = args.get("format") else {
        return Ok(None);
    };
    if !matches!(kind, "audio" | "zip") {
        return Err(message("format applies only to audio and zip exports"));
    }
    let format: AudioFormat = serde_json::from_value(value.clone())?;
    if !crate::audio_export::available(&state.resources).contains(&format) {
        return Err(message(format!(
            "Export format {value} has no encoder on this computer; choose one of get_context sections=[settings] export_formats"
        )));
    }
    Ok(Some(format))
}

pub(super) async fn preview_import(state: Arc<AppState>, args: Value) -> Result<Value> {
    let request = import_request(args)?;
    let operation = state.runtime.try_begin(OperationKind::Import)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = operation;
        value(crate::import::preview(&state.db, &request)?)
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

pub(super) async fn preview_move(state: Arc<AppState>, args: Value) -> Result<Value> {
    let destination = absolute(string(&args, "songs_dir")?)?;
    let operation = state.runtime.try_begin(OperationKind::Settings)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _operation = operation;
        value(crate::import::preview_move(
            &state.db,
            &destination.to_string_lossy(),
        )?)
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

pub(super) fn import<R: tauri::Runtime>(
    state: Arc<AppState>,
    app: &AppHandle<R>,
    args: Value,
) -> Result<Value> {
    let request = import_request(args)?;
    let operation = state.runtime.try_begin(OperationKind::Import)?;
    authorize(app, Path::new(&request.songs_dir))?;
    let cancel = operation.cancellation();
    let task = tasks::for_app(app).begin("import_library", cancel.clone())?;
    let result = task.accepted();
    let progress = task.clone();
    let app = app.clone();
    task.spawn(async move {
        let events = app.clone();
        let database = state.db.clone();
        let outcome = tauri::async_runtime::spawn_blocking(move || {
            let _operation = operation;
            let report = crate::import::progress::throttled(|update| {
                progress.progress(&update);
                let _ = events.emit("import-progress", update);
            });
            crate::import::import_library(&database, &request, &cancel, report)
        })
        .await
        .map_err(|error| message(error.to_string()))??;
        let _ = app.emit("settings-changed", ());
        state.changed(&app);
        value(outcome)
    });
    Ok(result)
}

pub(super) fn absolute(path: &str) -> Result<PathBuf> {
    let path = PathBuf::from(path);
    if !path.is_absolute() {
        return Err(message(
            "Select an absolute path accessible to the desktop app",
        ));
    }
    Ok(path)
}

fn import_request(args: Value) -> Result<crate::import::ImportRequest> {
    let request: crate::import::ImportRequest = serde_json::from_value(args)?;
    absolute(&request.root)?;
    absolute(&request.songs_dir)?;
    if let Some(source) = &request.songs_source {
        absolute(source)?;
    }
    Ok(request)
}
