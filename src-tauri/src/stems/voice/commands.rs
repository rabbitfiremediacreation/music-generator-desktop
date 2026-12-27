use super::{
    convert, engine_ready, ensure_available,
    library::{self, Kind},
    models, recording, supported, Overview, Request,
};
use crate::{
    audio_import::AUDIO_EXTENSIONS,
    download::ProgressEvents,
    error::{message, Result},
    runtime::{JobProgress, OperationKind},
    state::AppState,
    stems::{desktop::transfer, layer::Layer, model_layer::blocking},
};
use std::{path::PathBuf, sync::Arc};
use tauri::{ipc::Channel, AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

type Desktop<'a> = State<'a, Arc<AppState>>;

#[tauri::command]
pub fn stem_voices(state: Desktop<'_>) -> Result<Overview> {
    Ok(Overview {
        supported: supported(),
        engine_ready: engine_ready(&state),
        models: Kind::ALL
            .into_iter()
            .map(|kind| Ok((kind, models::status(&state, kind)?)))
            .collect::<Result<_>>()?,
        voices: library::list(&state.db.media()?)?,
    })
}

#[tauri::command]
pub async fn stem_voice_install_model(
    state: Desktop<'_>,
    app: AppHandle,
    kind: Kind,
) -> Result<()> {
    ensure_available(&state)?;
    let result = transfer(&state, &app, &models::transfer(kind), async |cancel| {
        let events = ProgressEvents::new(&app, "voice-model-download-progress");
        models::install(&state, kind, &cancel, |progress| events.report(progress)).await
    })
    .await;
    let _ = app.emit("stem-models-changed", ());
    result
}

/// Let the user pick the files of one voice. `None` means that they closed the dialog.
#[tauri::command]
pub async fn stem_voice_import(
    state: Desktop<'_>,
    app: AppHandle,
    title: String,
    request: library::Import,
) -> Result<Option<library::Voice>> {
    ensure_available(&state)?;
    request.validate()?;
    let Some(picked) = blocking(move || pick_files(&app, title)).await? else {
        return Ok(None);
    };
    let _operation = state.runtime.try_begin(OperationKind::Import)?;
    let work = crate::work_folder::create(&state.db.root)?;
    let picked = recording::decode(&state, picked, work.path()).await?;
    let media = state.db.media()?;
    blocking(move || library::import(&media, &request, &picked).map(Some)).await
}

/// Recordings and trained voices share one dialog. The picked files tell them apart.
fn pick_files(app: &AppHandle, title: String) -> Result<Option<Vec<PathBuf>>> {
    let extensions = [AUDIO_EXTENSIONS, &["pth", "index"]].concat();
    let mut dialog = app
        .dialog()
        .file()
        .set_title(&title)
        .add_filter(&title, &extensions);
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    dialog
        .blocking_pick_files()
        .map(|files| {
            files
                .into_iter()
                .map(|file| file.into_path().map_err(|_| message("stem_voice_files")))
                .collect()
        })
        .transpose()
}

#[tauri::command]
pub fn stem_voice_remove(state: Desktop<'_>, id: String) -> Result<()> {
    let _operation = state.runtime.try_begin(OperationKind::Models)?;
    library::remove(&state.db.media()?, &id)
}

#[tauri::command]
pub async fn stem_voice_convert(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
    request: Request,
    progress: Channel<JobProgress>,
) -> Result<Layer> {
    let operation = state.runtime.try_begin(OperationKind::StemGeneration)?;
    let result = convert(state.inner(), &id, request, &operation, |update| {
        state.work_changed(&app);
        let _ = progress.send(update);
    })
    .await;
    drop(operation);
    if result.is_ok() {
        state.changed(&app);
    } else {
        state.work_changed(&app);
    }
    result
}
