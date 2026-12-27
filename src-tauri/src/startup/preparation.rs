use super::*;

impl Startup {
    pub(super) async fn allowed(&self) -> bool {
        let allowed = *self
            .launch_allowed
            .get_or_init(|| async {
                match tauri::async_runtime::spawn_blocking(
                    crate::launch_location::installation_required,
                )
                .await
                {
                    Ok(required) => !required,
                    Err(error) => {
                        eprintln!("Startup location check failed; allowing startup: {error}");
                        true
                    }
                }
            })
            .await;
        allowed
    }

    pub(super) async fn require_allowed<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        attempt: u64,
    ) -> Result<()> {
        if self.allowed().await {
            return Ok(());
        }
        self.report(app, attempt, "installation_required", None);
        Err(message("Installation required"))
    }

    /// Gate initialization on the splash, reusing state on retry and after a frontend reload.
    pub async fn prepare<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        attempt: u64,
    ) -> Result<Arc<AppState>> {
        self.require_allowed(app, attempt).await?;
        self.ensure_current(attempt)?;
        self.initialize_logging()?;
        if !self.is_ready() {
            self.wait_for_splash(app, attempt).await?;
        }
        self.ensure_current(attempt)?;
        let _guard = self.initialization.lock().await;
        self.ensure_current(attempt)?;
        if let Some(state) = app.try_state::<Arc<AppState>>() {
            return Ok(state.inner().clone());
        }
        self.ensure_active(attempt)?;
        self.report(app, attempt, "data", None);
        let root = self.root.clone();
        let resources = self.resources.clone();
        let (state, claim) = tauri::async_runtime::spawn_blocking(move || -> Result<_> {
            let db = db::Database::open(&root)?;
            sandbox::initialize(&root)?;
            sandbox::share_with_engines(db.media()?.path());
            crate::stems::discard_leftovers(&db)?;
            crate::catalog::hugging_face::initialize(&root);
            crate::audio_export::cleanup_stale(&root);
            crate::install_staging::cleanup_stale(&root);
            let claim = crate::work_folder::claim(&root);
            Ok((Arc::new(AppState::new(db, resources)), claim))
        })
        .await
        .map_err(|e| message(e.to_string()))??;
        tracing::info!(
            elapsed_ms = self.started.elapsed().as_millis(),
            splash_ms = self.painted_ms.load(Ordering::Relaxed),
            "Startup data initialization finished"
        );
        app.manage(claim);
        app.manage(state.clone());
        tauri::async_runtime::spawn(jobs::worker(state.clone(), app.clone()));
        tauri::async_runtime::spawn(watch_downloads(state.clone(), app.clone()));
        tauri::async_runtime::spawn(logging::limit::watch(
            self.root.clone(),
            state.runtime.cancellation(),
        ));
        tauri::async_runtime::spawn(crate::phone_access::restore(
            state.clone(),
            crate::phone_access::library_events(app.clone()),
        ));
        if let Err(error) = crate::mcp::transport::start(state.clone(), app.clone()) {
            tracing::error!(%error, "MCP server could not start");
        }
        self.ensure_current(attempt)?;
        Ok(state)
    }

    async fn wait_for_splash<R: Runtime>(&self, app: &AppHandle<R>, attempt: u64) -> Result<()> {
        let mut painted = self.painted.subscribe();
        loop {
            self.ensure_current(attempt)?;
            let ready = tokio::time::timeout(
                std::time::Duration::from_secs(15),
                painted.wait_for(|ready| *ready == attempt || self.snapshot().attempt != attempt),
            )
            .await
            .map(|result| result.map(|_| ()));
            self.ensure_current(attempt)?;
            if let Ok(result) = ready {
                result.map_err(|error| message(error.to_string()))?;
                return Ok(());
            }
            let _transition = self.transition.lock().await;
            self.ensure_active(attempt)?;
            if self.automatic_retry.swap(true, Ordering::Relaxed) {
                self.report(app, attempt, "error", Some("startup_splash_timeout".into()));
                return Err(message("startup_splash_timeout"));
            }
            self.log_event(attempt, "Automatic splash retry")?;
            self.report(app, attempt, "starting", None);
            let result = app
                .get_webview_window("splash")
                .ok_or_else(|| message("Startup window is unavailable"))?
                .reload();
            if let Err(error) = result {
                self.report(app, attempt, "error", Some(error.to_string()));
                return Err(message(error.to_string()));
            }
        }
    }
}

async fn watch_downloads<R: Runtime>(state: Arc<AppState>, app: AppHandle<R>) {
    let stop = state.runtime.cancellation();
    let mut changes = crate::download::queue::changes();
    // Publish the current snapshot once, including transfers started before subscription.
    state.work_changed(&app);
    loop {
        tokio::select! {
            _ = stop.cancelled() => break,
            result = changes.changed() => {
                if result.is_err() {
                    break;
                }
                state.work_changed(&app);
            }
        }
    }
}
