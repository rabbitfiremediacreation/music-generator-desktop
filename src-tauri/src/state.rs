use crate::{
    db::Database,
    engine::{client::EngineClient, manager::EngineManager},
    error::{message, Result},
    runtime::{Operation, OperationKind, Runtime},
    types::Settings,
};
use std::{path::PathBuf, sync::Arc};
use tauri::{AppHandle, Emitter};

/// Keep the model loaded between songs, but return the memory after a longer break.
const FLASH_IDLE: std::time::Duration = std::time::Duration::from_secs(10 * 60);

pub struct AppState {
    pub db: Arc<Database>,
    pub resources: PathBuf,
    pub runtime: Arc<Runtime>,
    engine: EngineManager,
    pub(crate) flash: crate::flash::Flash,
    pub synthesis_probe: crate::synthesis_policy::Probe,
    pub(crate) stem_search: std::sync::Mutex<Option<tokio_util::sync::CancellationToken>>,
    pub(crate) master_preview: std::sync::Mutex<crate::mastering::latest_request::LatestRequest>,
    pub(crate) master_monitor: std::sync::Mutex<crate::mastering::monitor::Monitor>,
    pub(crate) master_effect: std::sync::Mutex<crate::mastering::latest_request::LatestRequest>,
    pub(crate) master_insert: std::sync::Mutex<crate::mastering::effect::live::Insert>,
    pub(crate) own_curves: crate::mastering::own_curves::Workbench,
    pub(crate) tokenizers: crate::text_budget::Tokenizers,
    pub(crate) training_files: crate::training::files::ChosenFiles,
    pub(crate) training_computer: Box<dyn crate::training::computer::Computer>,
    pub phone_access: crate::phone_access::PhoneAccess,
    pub folder_grants: crate::folder_grants::FolderGrants,
}

impl AppState {
    pub fn new(db: Database, resources: PathBuf) -> Self {
        let synthesis_probe = crate::synthesis_policy::Probe::with_data_root(db.root.clone());
        Self {
            db: Arc::new(db),
            resources,
            runtime: Arc::new(Runtime::default()),
            engine: EngineManager::default(),
            flash: Default::default(),
            synthesis_probe,
            tokenizers: Default::default(),
            training_files: Default::default(),
            training_computer: Box::new(crate::training::computer::ThisComputer),
            phone_access: Default::default(),
            folder_grants: Default::default(),
            stem_search: Default::default(),
            master_preview: Default::default(),
            master_monitor: Default::default(),
            master_effect: Default::default(),
            master_insert: Default::default(),
            own_curves: Default::default(),
        }
    }

    pub fn changed<R: tauri::Runtime>(&self, app: &AppHandle<R>) {
        let _ = app.emit("library-changed", ());
    }

    /// Separated tracks kept for masters came or went, so proposals and previews may have changed.
    pub(crate) fn master_tracks_changed<R: tauri::Runtime>(&self, app: &AppHandle<R>) {
        let _ = app.emit("master-tracks-changed", ());
    }

    /// An agent changed the own curves, so an open dialog has to ask for them again.
    pub(crate) fn master_curves_changed<R: tauri::Runtime>(&self, app: &AppHandle<R>) {
        let _ = app.emit("master-curves-changed", ());
    }

    /// A training made progress, or its state changed.
    pub(crate) fn training_changed<R: tauri::Runtime>(&self, app: &AppHandle<R>) {
        let _ = app.emit("training-changed", ());
        self.work_changed(app);
    }

    pub(crate) fn work_changed<R: tauri::Runtime>(&self, app: &AppHandle<R>) {
        let _ = app.emit("work-queue-changed", ());
    }

    pub(crate) fn ace_resources(&self) -> PathBuf {
        crate::engine_packages::ace_resources(&self.resources, &self.db.root)
    }

    pub(crate) fn refresh_engine_models(&self) {
        self.engine.refresh_models();
    }

    // Restore durable configuration without starting or scanning the engine.
    pub fn restore_setup(&self) -> Result<bool> {
        let complete = self.db.settings()?.setup_complete;
        self.runtime.set_configured(complete);
        Ok(complete)
    }

    pub async fn start_engine(
        &self,
        operation: &Operation,
        settings: &Settings,
    ) -> Result<EngineClient> {
        if !operation.belongs_to(&self.runtime) {
            return Err(message("Operation belongs to another runtime"));
        }
        if settings.model_provider != "ace-step" {
            return Err(message("Audio analysis is only available with ACE-Step. Choose ACE-Step in the ModelPicker"));
        }
        let resources = self.ace_resources();
        if !crate::engine::engine_path(&resources).is_file() {
            return Err(message("engine_install_required"));
        }
        // Both engines together would exceed the planned graphics memory.
        self.flash.stop();
        let cancel = operation.cancellation();
        if settings.setup_complete && operation.kind() != OperationKind::Setup {
            let mut verifier = crate::verification::ModelVerifier::open(&self.db.root);
            if !crate::catalog::verify(
                &crate::catalog::Selection::from_settings(settings),
                std::path::Path::new(&settings.models_dir),
                &mut verifier,
                &cancel,
            )
            .await?
            {
                return Err(message(
                    "Models are missing or invalid. Open Settings → Models → Music generation.",
                ));
            }
        }
        self.engine
            .start(&resources, &self.db.root.join("logs"), settings, &cancel)
            .await
    }

    pub(crate) async fn generate(
        &self,
        operation: &Operation,
        settings: &Settings,
        selection: &crate::catalog::Selection,
        params: &serde_json::Value,
        progress: impl Fn(crate::engine::progress::Progress),
    ) -> Result<(Vec<u8>, String, serde_json::Value)> {
        let cancel = operation.cancellation();
        if selection.provider == "ace-step" {
            let lora = crate::lora::saved(
                &self.db.root,
                std::path::Path::new(&settings.models_dir),
                selection,
                params,
            )?;
            let mut params = params.clone();
            crate::lora::ace_params(
                &mut params,
                lora.as_ref()
                    .map(|(adapter, requested)| (adapter, requested)),
            );
            let engine = self.start_engine(operation, settings).await?;
            if !params["remix"].is_null() {
                let reference = params["reference_audio"]
                    .as_str()
                    .ok_or_else(|| message("mulacover_reference_required"))?;
                let source = crate::reference_audio::resolve(&self.db.root, reference)?;
                return engine
                    .remix(&params, &selection.synthesis, &source, &cancel, progress)
                    .await
                    .map_err(|error| {
                        crate::engine::device::explain_silence(
                            error,
                            std::env::consts::OS,
                            settings.labs_older_gpus,
                        )
                    });
            }
            return engine
                .generate(
                    &params,
                    &selection.language,
                    &selection.synthesis,
                    &cancel,
                    progress,
                )
                .await;
        }
        if !operation.belongs_to(&self.runtime) || operation.kind() != OperationKind::Generation {
            return Err(message("Native generation requires a generation operation"));
        }
        crate::catalog::ensure_runtime(selection, &self.resources, &self.db.root)?;
        let flash =
            selection.provider == crate::flash::PROVIDER && !crate::labs::contains(selection);
        if flash {
            // Consecutive songs reuse the loaded model.
            self.engine.stop();
        } else {
            self.stop_engine();
        }
        let mut verifier = crate::verification::ModelVerifier::open(&self.db.root);
        if !crate::catalog::verify(
            selection,
            std::path::Path::new(&settings.models_dir),
            &mut verifier,
            &cancel,
        )
        .await?
        {
            return Err(crate::labs::missing_models(
                selection,
                "Models are missing or invalid. Open the ModelPicker to verify the selected files",
            ));
        }
        if flash {
            // Without the publisher's service the profile names the app's own engine.
            let profile = crate::catalog::catalog().profile(selection).cloned();
            let profile = profile.filter(|profile| !profile.capabilities.flash_service);
            let program = profile.as_ref().map(|profile| {
                let resources = profile.runtime.resources(&self.resources, &self.db.root);
                profile.runtime.executable(&resources)
            });
            let native = profile
                .as_ref()
                .zip(program.as_deref())
                .map(|(profile, program)| crate::flash::NativeEngine {
                    program,
                    version: &profile.runtime.revision,
                    low_vram: profile.engine_settings.as_ref().is_some_and(|offered| {
                        offered.low_vram_on(settings.flash_low_vram, crate::hardware::inspect())
                    }),
                });
            return crate::flash::generate(
                &self.flash,
                &self.db,
                operation,
                settings,
                selection,
                native,
                params,
                progress,
            )
            .await;
        }
        self.generate_native(settings, selection, params, &cancel, progress)
            .await
    }

    pub(crate) async fn generate_native(
        &self,
        settings: &Settings,
        selection: &crate::catalog::Selection,
        params: &serde_json::Value,
        cancel: &tokio_util::sync::CancellationToken,
        progress: impl Fn(crate::engine::progress::Progress),
    ) -> Result<(Vec<u8>, String, serde_json::Value)> {
        let catalog = crate::catalog::catalog();
        let profile = catalog
            .profile(selection)
            .ok_or_else(|| message("Unknown native generation profile"))?;
        let resources = profile.runtime.resources(&self.resources, &self.db.root);
        if crate::labs::contains(selection) {
            return crate::labs::generate(
                &self.db,
                &profile.runtime.executable(&resources),
                settings,
                selection,
                params,
                cancel,
                progress,
            )
            .await;
        }
        match selection.provider.as_str() {
            "text2midi" => {
                crate::engine::text2midi::generate(
                    profile,
                    &resources,
                    std::path::Path::new(&settings.models_dir),
                    &self.db.root,
                    params,
                    cancel,
                    progress,
                )
                .await
            }
            "diffrhythm2" => {
                crate::engine::diffrhythm2::generate(
                    &profile.runtime.executable(&resources),
                    &self.db.root,
                    settings,
                    selection,
                    params,
                    cancel,
                    progress,
                )
                .await
            }
            "audiocraft" => {
                crate::engine::audiocraft::generate(
                    &resources,
                    &self.db.root,
                    settings,
                    profile,
                    params,
                    cancel,
                    progress,
                )
                .await
            }
            "heartmula" => {
                crate::engine::heartmula::generate(
                    &resources,
                    &self.db.root,
                    settings,
                    profile,
                    params,
                    cancel,
                    progress,
                )
                .await
            }
            "yue2" => {
                crate::engine::yue2::generate(
                    &profile.runtime.executable(&resources),
                    &profile.platform(crate::hardware::inspect())?.backend,
                    &self.db.root,
                    settings,
                    params,
                    cancel,
                    progress,
                )
                .await
            }
            "mulacover" => {
                crate::engine::mulacover::generate(
                    &resources,
                    &self.db.root,
                    settings,
                    profile,
                    params,
                    cancel,
                    progress,
                )
                .await
            }
            "stable-audio-3" => {
                crate::engine::stable_audio::generate(
                    &resources,
                    &self.db.root,
                    settings,
                    profile,
                    params,
                    cancel,
                    progress,
                )
                .await
            }
            "magenta-realtime-2" => {
                let executable = profile.runtime.executable(&resources);
                let models = std::path::Path::new(&settings.models_dir);
                crate::engine::magenta::generate(
                    &executable,
                    models,
                    &self.db.root,
                    params,
                    cancel,
                    progress,
                )
                .await
            }
            "mimetic-a0" => {
                crate::engine::mimetic::generate(
                    &resources,
                    &self.db.root,
                    settings,
                    profile,
                    params,
                    cancel,
                    progress,
                )
                .await
            }
            "minimax-music3" => {
                let platform = profile.platform(crate::hardware::inspect())?;
                let models = std::path::Path::new(&settings.models_dir);
                let base = models.join("MiniMax-Music3-GGUF");
                let adapted =
                    crate::lora::minimax_model(&self.db.root, models, selection, params, cancel)
                        .await?;
                let job = crate::engine::native::WavJob {
                    executable: &profile.runtime.executable(&resources),
                    model_folder: adapted
                        .as_ref()
                        .map_or(base.as_path(), tempfile::TempDir::path),
                    data_root: &self.db.root,
                    log_name: "minimax-music3.log",
                    backend: &platform.backend,
                    timeout: std::time::Duration::from_secs_f64(settings.timeout_minutes * 60.0),
                };
                let (audio, extension, mut metadata) =
                    crate::engine::minimax_music3::generate(&job, params, cancel, progress).await?;
                metadata["runtime"] = profile.runtime.name.clone().into();
                metadata["runtime_revision"] = profile.runtime.revision.clone().into();
                Ok((audio, extension, metadata))
            }
            _ => Err(message(
                "This model provider has no native generation adapter",
            )),
        }
    }

    pub fn stop_engine(&self) {
        self.engine.stop();
        self.flash.stop();
    }

    /// Sleep until new work arrives and unload an idle Flash service in the meantime.
    pub(crate) async fn wait_for_work(self: &Arc<Self>) {
        let wait = self.runtime.wait();
        tokio::pin!(wait);
        if self.flash.service.is_running() {
            tokio::select! {
                _ = &mut wait => return,
                _ = tokio::time::sleep(FLASH_IDLE) => {}
            }
            let state = self.clone();
            let _ = tokio::task::spawn_blocking(move || state.flash.stop()).await;
        }
        wait.await;
    }
    pub(crate) fn apply_engine_settings(&self, before: &Settings, after: &Settings) {
        self.engine.apply_settings(before, after);
    }
    pub async fn health(&self) -> serde_json::Value {
        self.engine.health(self.runtime.is_ready()).await
    }
    pub fn backend_status(&self) -> crate::engine::backend_status::BackendStatus {
        self.engine.backend_status()
    }
    pub fn begin_shutdown(&self) {
        self.runtime.shutdown();
    }
}
