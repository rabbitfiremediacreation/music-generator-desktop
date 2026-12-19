use super::{catalog, directory, hub, install, read, Adapter, Source, MODEL_FOLDER};
use crate::{
    catalog::Selection,
    db::Database,
    error::{message, Error, Result},
    runtime::OperationKind,
    state::AppState,
};
use serde::Serialize;
use std::{path::Path, sync::Arc};
use tauri::{AppHandle, Emitter, State};

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Compatibility {
    Compatible,
    DifferentBase,
    Unknown,
    Unavailable,
}

#[derive(Serialize)]
pub(crate) struct SearchResult {
    adapter: Adapter,
    compatibility: Compatibility,
}

fn classify(adapter: &Adapter, selection: &Selection, profile_available: bool) -> Compatibility {
    if adapter.base.is_none() {
        Compatibility::Unknown
    } else if !adapter.supports(selection) {
        Compatibility::DifferentBase
    } else if !profile_available {
        Compatibility::Unavailable
    } else {
        Compatibility::Compatible
    }
}

fn hub_failure(error: Error) -> Error {
    match &error {
        Error::Http(cause) if cause.is_connect() || cause.is_timeout() => {
            message("lora_search_offline")
        }
        _ => error,
    }
}

#[tauri::command]
pub(crate) fn list_lora_suggestions(
    state: State<'_, Arc<AppState>>,
    selection: Selection,
) -> Result<catalog::Suggestions> {
    catalog::suggestions(
        &selection,
        state.db.settings()?.expert_mode,
        crate::hardware::inspect(),
    )
}

#[tauri::command]
pub(crate) async fn search_loras(
    state: State<'_, Arc<AppState>>,
    query: String,
    selection: Selection,
) -> Result<Vec<SearchResult>> {
    let available = catalog::profile_available(
        &selection,
        state.db.settings()?.expert_mode,
        crate::hardware::inspect(),
    );
    let adapters = hub::search(&state.db.root, &query, &selection)
        .await
        .map_err(hub_failure)?;
    Ok(adapters
        .into_iter()
        .map(|adapter| SearchResult {
            compatibility: classify(&adapter, &selection, available),
            adapter,
        })
        .collect())
}

#[tauri::command]
pub(crate) async fn install_lora(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    selection: Selection,
    source: Source,
) -> Result<()> {
    download(&state, &app, &selection, InstallRequest::Manual(source)).await
}

#[tauri::command]
pub(crate) async fn install_curated_lora(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    selection: Selection,
    catalog_id: String,
    entry_id: String,
) -> Result<()> {
    let entry = catalog::installable_entry(
        &selection,
        &catalog_id,
        &entry_id,
        state.db.settings()?.expert_mode,
        crate::hardware::inspect(),
    )?;
    download(&state, &app, &selection, InstallRequest::Catalog(entry)).await
}

enum InstallRequest {
    Manual(Source),
    Catalog(&'static catalog::Entry),
}

async fn download(
    state: &AppState,
    app: &AppHandle,
    selection: &Selection,
    request: InstallRequest,
) -> Result<()> {
    let adapter_id = match &request {
        InstallRequest::Manual(source) => source.id(),
        InstallRequest::Catalog(entry) => entry.source.id(),
    };
    let transfer = state.runtime.transfer("lora", &adapter_id)?;
    let progress = crate::download::ProgressEvents::new(app, "lora-download-progress");
    let cancel = transfer.cancellation();
    let report = |update| progress.report(update);
    let result = match request {
        InstallRequest::Manual(source) => {
            install::install(state, selection, source, &cancel, report).await
        }
        InstallRequest::Catalog(entry) => {
            install::install_pinned(state, selection, entry, &cancel, report).await
        }
    };
    drop(transfer);
    drop(progress);
    let _ = app.emit("models-changed", ());
    state.changed(app);
    result.map_err(hub_failure)
}

/// Whether a song or a rendition that still has to be computed uses the adapter.
fn is_needed(db: &Database, id: &str) -> Result<bool> {
    Ok(db.lock().query_row(
        "SELECT EXISTS(SELECT 1 FROM songs WHERE (status IN ('queued','running')
             OR id IN (SELECT song_id FROM song_renditions WHERE status IN ('queued','running'))) AND
             (json_extract(params,'$.lora.id')=?1 OR json_extract(params,'$.yue2_nar_lora.id')=?1))",
        [id],
        |row| row.get(0),
    )?)
}

#[tauri::command]
pub(crate) fn remove_lora(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    id: String,
) -> Result<()> {
    let _operation = state.runtime.try_begin(OperationKind::Models)?;
    let settings = state.db.settings()?;
    let models = Path::new(&settings.models_dir);
    read(models, &id)?;
    if is_needed(&state.db, &id)? {
        return Err(message("lora_in_use"));
    }
    let target = directory(models, MODEL_FOLDER, &id)?;
    let trash = tempfile::Builder::new()
        .prefix(".remove-")
        .tempdir_in(models.join(MODEL_FOLDER))?;
    std::fs::rename(target, trash.path().join("adapter"))?;
    state.refresh_engine_models();
    let _ = app.emit("models-changed", ());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_distinguishes_exact_other_unknown_and_unavailable_bases() {
        let sft = Selection {
            provider: "ace-step".into(),
            synthesis: "acestep-v15-sft-Q8_0.gguf".into(),
            language: "acestep-5Hz-lm-0.6B-Q8_0.gguf".into(),
        };
        let xl = Selection {
            synthesis: "acestep-v15-xl-sft-Q8_0.gguf".into(),
            ..sft.clone()
        };
        let source = Source {
            repository: "TTS-AGI/acestep-vocals-lora".into(),
            revision: "cdc50b6a5a4a384d387dd91adfe47cd10f94aebb".into(),
            directory: "variants/D_sft2b_r128".into(),
            weights: None,
            local: false,
        };
        let mut adapter = Adapter {
            id: source.id(),
            source,
            license: None,
            base: Some("acestep-v15-sft".into()),
            base_revision: None,
            yue_stage: None,
            minimax_stage: None,
            bytes: 0,
            weights_sha256: String::new(),
            config_sha256: String::new(),
        };
        assert_eq!(classify(&adapter, &sft, true), Compatibility::Compatible);
        assert_eq!(classify(&adapter, &xl, true), Compatibility::DifferentBase);
        assert_eq!(classify(&adapter, &sft, false), Compatibility::Unavailable);
        adapter.base = None;
        assert_eq!(classify(&adapter, &sft, true), Compatibility::Unknown);
    }

    /// The answer comes before any request: neither the query nor the source exists.
    #[tokio::test]
    async fn nothing_is_searched_or_downloaded_for_flash() {
        let root = tempfile::tempdir().unwrap();
        let selection = Selection {
            provider: crate::flash::PROVIDER.into(),
            synthesis: "ace-music-flash-mlx-4bit".into(),
            language: String::new(),
        };
        let searched = hub::search(root.path(), "", &selection).await;
        let source = Source {
            repository: String::new(),
            revision: String::new(),
            directory: String::new(),
            weights: None,
            local: false,
        };
        let pinned = hub::pinned(root.path(), source, &selection.provider, None).await;
        for refused in [searched.err(), pinned.err()] {
            assert_eq!(refused.unwrap().to_string(), "flash_lora_local_only");
        }
    }

    #[test]
    fn an_adapter_stays_while_a_song_or_its_rendition_needs_it() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        assert!(!is_needed(&db, "ab").unwrap());
        db.lock()
            .execute_batch(
                "INSERT INTO songs(id,group_id,created_at,status,caption,seed,params)
                     VALUES('song','group','2026-01-01','done','piano',7,'{\"lora\":{\"id\":\"ab\"}}');",
            )
            .unwrap();
        assert!(!is_needed(&db, "ab").unwrap());
        db.lock()
            .execute_batch(
                "INSERT INTO song_renditions(id,song_id,steps,status,created_at)
                     VALUES('rendition','song',32,'queued','2026-01-01');",
            )
            .unwrap();
        assert!(is_needed(&db, "ab").unwrap());
        assert!(!is_needed(&db, "cd").unwrap());
    }
}
