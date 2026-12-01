use crate::{
    error::{message, Error, Result},
    runtime::{Operation, OperationKind},
    state::AppState,
    types::{Settings, UpdateStream},
};
use std::{path::Path, sync::Arc};
use tokio_util::sync::CancellationToken;

mod library_move;
mod patch;
pub use patch::{validate_settings, SettingsPatch};

/// Settings and setup share the same authorization, file move and durable commit path.
pub async fn save(
    state: Arc<AppState>,
    values: SettingsPatch,
    authorize: impl FnOnce(&Path) -> Result<()>,
) -> Result<Settings> {
    save_with_progress(state, values, authorize, |_| {}).await
}

pub async fn save_with_progress(
    state: Arc<AppState>,
    values: SettingsPatch,
    authorize: impl FnOnce(&Path) -> Result<()>,
    progress: impl Fn(crate::import::ImportProgress) + Send + 'static,
) -> Result<Settings> {
    if values.preferences_only() {
        return state.runtime.update_preferences(|| {
            state.db.set_preferences(
                values.expert_mode,
                values.cpu_iteration_behavior,
                values.update_stream,
                values.generate_cover_art,
                values.stem_engine,
            )?;
            state.db.settings()
        });
    }
    let change = Change::begin(state.clone(), values.operation_kind())?;
    let stream = values.update_stream;
    let settings = values.apply(state.db.settings()?, &state.db.root, &state.resources)?;
    change
        .commit_with_progress(async { Ok(settings) }, stream, authorize, progress)
        .await
}

pub(crate) struct Change {
    state: Arc<AppState>,
    operation: Operation,
    committed: bool,
}

impl Change {
    pub(crate) fn begin(state: Arc<AppState>, kind: OperationKind) -> Result<Self> {
        assert!(matches!(
            kind,
            OperationKind::Setup | OperationKind::Settings | OperationKind::ModelFolder
        ));
        let operation = state.runtime.try_begin(kind)?;
        Ok(Self {
            state,
            operation,
            committed: false,
        })
    }

    pub(crate) fn operation(&self) -> &Operation {
        &self.operation
    }
    pub(crate) fn cancellation(&self) -> CancellationToken {
        self.operation.cancellation()
    }

    pub(crate) async fn commit(
        self,
        tested: impl std::future::Future<Output = Result<Settings>>,
        authorize: impl FnOnce(&Path) -> Result<()>,
    ) -> Result<Settings> {
        self.commit_with_progress(tested, None, authorize, |_| {})
            .await
    }

    async fn commit_with_progress(
        mut self,
        tested: impl std::future::Future<Output = Result<Settings>>,
        stream: Option<UpdateStream>,
        authorize: impl FnOnce(&Path) -> Result<()>,
        progress: impl Fn(crate::import::ImportProgress) + Send + 'static,
    ) -> Result<Settings> {
        let settings = tested.await?;
        validate_settings(&settings)?;
        let cancel = self.cancellation();
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let before = self.state.db.settings()?;
        let folders_changed =
            before.songs_dir != settings.songs_dir || before.models_dir != settings.models_dir;
        if folders_changed && self.state.db.busy()? {
            return Err(message(
                "Finish or cancel queued songs before changing folders",
            ));
        }
        authorize(Path::new(&settings.songs_dir))?;
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        // Move the permit into the blocking commit so dropping the caller cannot unlock
        // configuration while filesystem work is still running.
        tokio::task::spawn_blocking(move || {
            prepare_models_folder(&before, &settings)?;
            library_move::commit(&self.state.db, &settings, stream, &cancel, progress)?;
            if self.operation.kind() != OperationKind::Setup {
                self.state.apply_engine_settings(&before, &settings);
            }
            self.state.runtime.set_configured(settings.setup_complete);
            self.committed = true;
            drop(self);
            Ok(settings)
        })
        .await
        .map_err(|e| message(e.to_string()))?
    }
}

/// A new model folder is created and granted, never filled: models stay where they are.
fn prepare_models_folder(before: &Settings, after: &Settings) -> Result<()> {
    if before.models_dir == after.models_dir {
        return Ok(());
    }
    let folder = Path::new(&after.models_dir);
    std::fs::create_dir_all(folder).map_err(|_| message("path_access"))?;
    crate::sandbox::remember(folder).map_err(|_| message("path_access"))
}

impl Drop for Change {
    fn drop(&mut self) {
        if !self.committed && self.operation.kind() == OperationKind::Setup {
            self.state.stop_engine();
        }
    }
}

#[cfg(test)]
mod model_folder_tests;
#[cfg(test)]
mod tests;
