use super::*;
use crate::{db::Database, error::Error, flash::DitPrecision, types::GenerateRequest};
use serde_json::json;
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    sync::Arc,
};

#[tokio::test]
async fn moving_and_deleting_a_song_also_moves_and_deletes_its_cover() {
    let library = Library::new();
    let id = library
        .db
        .enqueue(&GenerateRequest {
            title: "Violet Horizon".into(),
            prompt: "electronic, aurora".into(),
            ..Default::default()
        })
        .unwrap()
        .remove(0);
    library.db.claim_next().unwrap();
    let filename = format!("{id}.cover.png");
    let original = library.original.parent().unwrap().join(&filename);
    std::fs::write(&original, b"cover bytes").unwrap();
    std::fs::write(
        library.original.with_file_name("violet.wav"),
        b"audio bytes",
    )
    .unwrap();
    library
        .db
        .finish(
            &id,
            "violet.wav",
            &json!({ "cover_art": { "model": "SDXS-512 DreamShaper" } }),
        )
        .unwrap();

    save(
        library.state.clone(),
        SettingsPatch {
            songs_dir: Some(library.proposed.songs_dir.clone()),
            ..Default::default()
        },
        |_| Ok(()),
    )
    .await
    .unwrap();
    let destination = Path::new(&library.proposed.songs_dir).join(filename);
    assert!(!original.exists());
    assert_eq!(std::fs::read(&destination).unwrap(), b"cover bytes");
    assert_eq!(
        library.db.song(&id).unwrap().cover_path.as_deref(),
        destination.to_str()
    );
    library.db.trash_song(&id).unwrap();
    assert!(destination.exists());
    library.db.purge_songs(&[id]).unwrap();
    assert!(!destination.exists());
}

#[tokio::test]
async fn moving_the_library_takes_songs_in_the_trash_along() {
    let library = Library::new();
    let id = library.db.songs(&Default::default()).unwrap()[0].id.clone();
    library.db.trash_song(&id).unwrap();
    let patch = SettingsPatch {
        songs_dir: Some(library.proposed.songs_dir.clone()),
        ..Default::default()
    };
    save(library.state.clone(), patch, |_| Ok(()))
        .await
        .unwrap();
    assert!(!library.original.exists());
    library.db.restore_song(&id).unwrap();
    let path = library.db.song(&id).unwrap().path.unwrap();
    assert!(Path::new(&path).starts_with(&library.proposed.songs_dir));
    assert_eq!(std::fs::read(path).unwrap(), b"original audio");
}

struct Library {
    root: tempfile::TempDir,
    db: Arc<Database>,
    state: Arc<AppState>,
    original: PathBuf,
    proposed: Settings,
}

impl Library {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let mut settings = db.settings().unwrap();
        settings.setup_complete = true;
        db.save_settings(&settings).unwrap();
        let id = db
            .enqueue(&GenerateRequest {
                title: "Saved song".into(),
                prompt: "rain".into(),
                variants: 1,
                ..Default::default()
            })
            .unwrap()[0]
            .clone();
        db.claim_next().unwrap();
        let original = PathBuf::from(&settings.songs_dir).join("saved.wav");
        std::fs::create_dir_all(original.parent().unwrap()).unwrap();
        std::fs::write(&original, b"original audio").unwrap();
        db.finish(&id, "saved.wav", &json!({})).unwrap();
        let state = Arc::new(AppState::new(db, root.path().join("resources")));
        state.restore_setup().unwrap();
        let db = state.db.clone();
        let mut proposed = settings;
        proposed.songs_dir = root.path().join("new songs").to_string_lossy().into();
        proposed.tested_fingerprint = "new hardware test".into();
        Self {
            root,
            db,
            state,
            original,
            proposed,
        }
    }

    fn assert_unchanged(&self) {
        assert_eq!(std::fs::read(&self.original).unwrap(), b"original audio");
        assert_eq!(
            Path::new(&self.db.settings().unwrap().songs_dir),
            self.original.parent().unwrap()
        );
        assert!(self.db.settings().unwrap().setup_complete);
        assert!(self.state.runtime.is_ready());
        assert_ne!(
            self.db.settings().unwrap().tested_fingerprint,
            self.proposed.tested_fingerprint
        );
        assert!(!Path::new(&self.proposed.songs_dir)
            .join("saved.wav")
            .exists());
    }
}

#[tokio::test]
async fn failed_or_cancelled_hardware_test_keeps_the_existing_library() {
    for error in [message("Hardware self-test failed"), Error::Cancelled] {
        let library = Library::new();
        let change = Change::begin(library.state.clone(), OperationKind::Setup).unwrap();
        let result = change
            .commit(
                async {
                    library.assert_unchanged();
                    Err(error)
                },
                |_| panic!("Failed setup must not grant new access"),
            )
            .await;
        assert!(result.is_err());
        library.assert_unchanged();
    }
}

#[tokio::test]
async fn cancellation_at_the_end_of_the_test_does_not_move_songs() {
    let library = Library::new();
    let change = Change::begin(library.state.clone(), OperationKind::Setup).unwrap();
    let cancel = change.cancellation();
    let result = change
        .commit(
            async {
                cancel.cancel();
                Ok(library.proposed.clone())
            },
            |_| panic!("Cancelled setup must not grant new access"),
        )
        .await;
    assert!(matches!(result, Err(Error::Cancelled)));
    library.assert_unchanged();
}

#[tokio::test]
async fn denied_playback_access_leaves_the_old_folder_and_settings_intact() {
    let library = Library::new();
    let change = Change::begin(library.state.clone(), OperationKind::Setup).unwrap();
    let result = change
        .commit(async { Ok(library.proposed.clone()) }, |_| {
            Err(message("Playback access denied"))
        })
        .await;
    assert!(result.is_err());
    library.assert_unchanged();
}

#[tokio::test]
async fn cancellation_after_playback_authorization_still_preserves_the_library() {
    let library = Library::new();
    let change = Change::begin(library.state.clone(), OperationKind::Setup).unwrap();
    let cancel = change.cancellation();
    let result = change
        .commit(async { Ok(library.proposed.clone()) }, |_| {
            cancel.cancel();
            Ok(())
        })
        .await;
    assert!(matches!(result, Err(Error::Cancelled)));
    library.assert_unchanged();
}

#[tokio::test]
async fn setup_without_a_folder_change_preserves_queued_jobs() {
    let library = Library::new();
    let id = library
        .db
        .enqueue(&GenerateRequest {
            prompt: "waiting song".into(),
            variants: 1,
            ..Default::default()
        })
        .unwrap()[0]
        .clone();
    let mut proposed = library.proposed.clone();
    proposed.songs_dir = library.db.settings().unwrap().songs_dir;
    Change::begin(library.state.clone(), OperationKind::Setup)
        .unwrap()
        .commit(async { Ok(proposed) }, |_| Ok(()))
        .await
        .unwrap();
    assert_eq!(library.db.song(&id).unwrap().status, "queued");
    assert_eq!(std::fs::read(&library.original).unwrap(), b"original audio");
}

#[tokio::test]
async fn successful_setup_grants_playback_before_moving_and_saving() {
    let library = Library::new();
    let granted = AtomicBool::new(false);
    let change = Change::begin(library.state.clone(), OperationKind::Setup).unwrap();
    let settings = change
        .commit(
            async {
                library.assert_unchanged();
                assert!(!granted.load(Ordering::SeqCst));
                Ok(library.proposed.clone())
            },
            |songs| {
                library.assert_unchanged();
                assert_eq!(songs, library.root.path().join("new songs"));
                granted.store(true, Ordering::SeqCst);
                Ok(())
            },
        )
        .await
        .unwrap();
    assert!(granted.load(Ordering::SeqCst));
    assert!(!library.original.exists());
    assert_eq!(
        std::fs::read(Path::new(&settings.songs_dir).join("saved.wav")).unwrap(),
        b"original audio"
    );
    assert_eq!(
        library.db.settings().unwrap().tested_fingerprint,
        "new hardware test"
    );
    assert_eq!(library.db.settings().unwrap().songs_dir, settings.songs_dir);
}

#[tokio::test]
async fn settings_use_the_same_authorize_before_move_contract_as_setup() {
    let library = Library::new();
    let patch = SettingsPatch {
        songs_dir: Some(library.proposed.songs_dir.clone()),
        timeout_minutes: Some(45.0),
        lm_device: Some("cpu".into()),
        ..Default::default()
    };
    let settings = save(library.state.clone(), patch, |_| {
        library.assert_unchanged();
        assert!(library.state.runtime.enqueue(|| Ok(())).is_err());
        Ok(())
    })
    .await
    .unwrap();
    assert_eq!(settings.timeout_minutes, 45.0);
    assert_eq!(settings.lm_device, "cpu");
    assert_eq!(library.db.settings().unwrap().songs_dir, settings.songs_dir);
    assert!(!library.original.exists());
    assert_eq!(
        std::fs::read(Path::new(&settings.songs_dir).join("saved.wav")).unwrap(),
        b"original audio"
    );
    assert!(library.state.runtime.enqueue(|| Ok(())).is_ok());
}

#[tokio::test]
async fn a_song_folder_from_the_webview_is_authorized_only_after_a_native_selection() {
    let library = Library::new();
    let patch = || SettingsPatch {
        songs_dir: Some(library.proposed.songs_dir.clone()),
        ..Default::default()
    };
    let policy = |songs: &Path| library.state.folder_grants.ensure(&library.db, songs);
    let error = save(library.state.clone(), patch(), policy)
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), "path_select");
    library.assert_unchanged();
    assert!(!library.state.runtime.is_busy());
    library
        .state
        .folder_grants
        .grant(PathBuf::from(&library.proposed.songs_dir));
    let settings = save(library.state.clone(), patch(), policy).await.unwrap();
    assert_eq!(settings.songs_dir, library.proposed.songs_dir);
    assert!(!library.original.exists());
}

#[tokio::test]
async fn flash_engine_settings_keep_the_defaults_until_a_known_value_is_saved() {
    let library = Library::new();
    let saved = || {
        let settings = library.db.settings().unwrap();
        (settings.flash_dit_precision, settings.flash_low_vram)
    };
    assert_eq!(saved(), (DitPrecision::Bf16, false));
    let patch = json!({"flash_dit_precision": "8-bit", "flash_low_vram": true});
    let patch = serde_json::from_value(patch).unwrap();
    save(library.state.clone(), patch, |_| Ok(()))
        .await
        .unwrap();
    assert_eq!(saved(), (DitPrecision::Bits8, true));
    for unknown in ["FP16", "bf16", ""] {
        let patch = json!({"flash_dit_precision": unknown});
        assert!(serde_json::from_value::<SettingsPatch>(patch).is_err());
    }
}

#[tokio::test]
async fn labs_features_stay_off_until_their_preference_is_saved() {
    let library = Library::new();
    let switches = |settings: &Settings| {
        [
            settings.labs_new_lyrics,
            settings.labs_voices,
            settings.labs_older_gpus,
            settings.labs_training,
            settings.labs_vst3,
            settings.labs_debug_tools,
            settings.labs_sound_effects,
            settings.labs_rerecord,
            settings.labs_chord_sheet,
            settings.labs_lead_sheet,
        ]
    };
    assert_eq!(switches(&library.db.settings().unwrap()), [false; 10]);
    for enabled in [true, false] {
        let patch = SettingsPatch {
            labs_new_lyrics: Some(enabled),
            labs_voices: Some(enabled),
            labs_older_gpus: Some(enabled),
            labs_training: Some(enabled),
            labs_vst3: Some(enabled),
            labs_debug_tools: Some(enabled),
            labs_sound_effects: Some(enabled),
            labs_rerecord: Some(enabled),
            labs_chord_sheet: Some(enabled),
            labs_lead_sheet: Some(enabled),
            ..Default::default()
        };
        assert!(patch.preferences_only());
        let saved = save(library.state.clone(), patch, |_| Ok(()))
            .await
            .unwrap();
        assert_eq!(switches(&saved), [enabled; 10]);
        assert_eq!(switches(&library.db.settings().unwrap()), [enabled; 10]);
    }
}

#[tokio::test]
async fn resetting_the_song_folder_to_its_default_needs_no_new_selection() {
    let library = Library::new();
    let external = library.proposed.songs_dir.clone();
    library.state.folder_grants.grant(PathBuf::from(&external));
    let policy = |songs: &Path| library.state.folder_grants.ensure(&library.db, songs);
    let moved = SettingsPatch {
        songs_dir: Some(external),
        ..Default::default()
    };
    save(library.state.clone(), moved, policy).await.unwrap();
    let state = Arc::new(AppState::new(
        Database::open(library.root.path()).unwrap(),
        library.root.path().join("resources"),
    ));
    state.restore_setup().unwrap();
    let reset = SettingsPatch {
        songs_dir: Some(String::new()),
        ..Default::default()
    };
    let settings = save(state.clone(), reset, |songs| {
        state.folder_grants.ensure(&state.db, songs)
    })
    .await
    .unwrap();
    assert_eq!(
        Path::new(&settings.songs_dir),
        library.root.path().join("songs")
    );
}

#[tokio::test]
async fn device_changes_are_durable_and_rejected_during_engine_work() {
    let library = Library::new();
    for device in ["cpu", "auto"] {
        let saved = save(
            library.state.clone(),
            SettingsPatch {
                lm_device: Some(device.into()),
                ..Default::default()
            },
            |_| Ok(()),
        )
        .await
        .unwrap();
        assert_eq!(saved.lm_device, device);
        let reopened = Database::open(library.root.path()).unwrap();
        assert_eq!(reopened.settings().unwrap().lm_device, device);
        assert_eq!(
            reopened.settings().unwrap().songs_dir,
            library.db.settings().unwrap().songs_dir
        );
    }
    for kind in [OperationKind::Generation, OperationKind::Analysis] {
        let operation = library.state.runtime.try_begin(kind).unwrap();
        assert!(save(
            library.state.clone(),
            SettingsPatch {
                lm_device: Some("cpu".into()),
                ..Default::default()
            },
            |_| Ok(())
        )
        .await
        .is_err());
        assert_eq!(library.db.settings().unwrap().lm_device, "auto");
        assert!(!operation.cancellation().is_cancelled());
    }
}

#[tokio::test]
async fn settings_authorization_failure_changes_neither_files_nor_other_settings() {
    let library = Library::new();
    let before = serde_json::to_value(library.db.settings().unwrap()).unwrap();
    let patch = SettingsPatch {
        songs_dir: Some(library.proposed.songs_dir.clone()),
        timeout_minutes: Some(45.0),
        ..Default::default()
    };
    assert!(
        save(library.state.clone(), patch, |_| Err(message("denied")))
            .await
            .is_err()
    );
    library.assert_unchanged();
    assert_eq!(
        serde_json::to_value(library.db.settings().unwrap()).unwrap(),
        before
    );
    assert!(!library.state.runtime.is_busy());
}

#[tokio::test]
async fn sqlite_failure_rolls_back_copies_and_the_entire_settings_change() {
    let library = Library::new();
    let before = serde_json::to_value(library.db.settings().unwrap()).unwrap();
    library.db.lock().execute_batch("CREATE TRIGGER reject_settings BEFORE INSERT ON settings WHEN NEW.key='lm_device' BEGIN SELECT RAISE(ABORT,'injected failure'); END;").unwrap();
    let patch = SettingsPatch {
        songs_dir: Some(library.proposed.songs_dir.clone()),
        timeout_minutes: Some(45.0),
        ..Default::default()
    };
    assert!(save(library.state.clone(), patch, |_| Ok(()))
        .await
        .is_err());
    library.assert_unchanged();
    assert_eq!(
        serde_json::to_value(library.db.settings().unwrap()).unwrap(),
        before
    );
    assert_eq!(
        std::fs::read_dir(&library.proposed.songs_dir)
            .unwrap()
            .count(),
        0
    );
}

#[tokio::test]
async fn invalid_settings_fail_before_authorization_or_side_effects() {
    for patch in [
        SettingsPatch {
            songs_dir: Some("relative".into()),
            ..Default::default()
        },
        SettingsPatch {
            timeout_minutes: Some(0.0),
            ..Default::default()
        },
        SettingsPatch {
            lm_device: Some("unknown".into()),
            ..Default::default()
        },
        SettingsPatch {
            export_format: Some("unknown".into()),
            ..Default::default()
        },
    ] {
        let library = Library::new();
        assert!(save(library.state.clone(), patch, |_| panic!(
            "Invalid settings cannot authorize folders"
        ))
        .await
        .is_err());
        library.assert_unchanged();
        assert!(!library.state.runtime.is_busy());
    }
}

#[tokio::test]
async fn an_aborted_setup_validation_releases_admission_without_losing_configuration() {
    let library = Library::new();
    let state = library.state.clone();
    let (sent, received) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        let change = Change::begin(state, OperationKind::Setup).unwrap();
        sent.send(change.cancellation()).unwrap();
        change.commit(std::future::pending(), |_| Ok(())).await
    });
    let cancel = received.await.unwrap();
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(cancel.is_cancelled());
    library.assert_unchanged();
    assert!(library.state.runtime.enqueue(|| Ok(())).is_ok());
}

#[tokio::test]
async fn an_aborted_settings_caller_does_not_release_an_inflight_commit() {
    let library = Library::new();
    let blocker = rusqlite::Connection::open(library.root.path().join("music.db")).unwrap();
    blocker.execute_batch("BEGIN IMMEDIATE").unwrap();
    let state = library.state.clone();
    let (authorized, ready) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        save(
            state,
            SettingsPatch {
                timeout_minutes: Some(45.0),
                ..Default::default()
            },
            |_| {
                authorized.send(()).unwrap();
                Ok(())
            },
        )
        .await
    });
    ready.await.unwrap();
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert!(library
        .state
        .runtime
        .try_begin(OperationKind::Setup)
        .is_err());
    blocker.execute_batch("ROLLBACK").unwrap();
    let _next = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        library.state.runtime.begin(OperationKind::Analysis),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(library.db.settings().unwrap().timeout_minutes, 45.0);
    assert_eq!(std::fs::read(&library.original).unwrap(), b"original audio");
}

#[tokio::test]
async fn expert_preference_can_change_during_engine_work_but_not_exclusive_operations() {
    for kind in [
        OperationKind::Generation,
        OperationKind::Analysis,
        OperationKind::Setup,
        OperationKind::Models,
        OperationKind::Settings,
        OperationKind::Startup,
        OperationKind::Import,
    ] {
        let library = Library::new();
        let operation = library.state.runtime.try_begin(kind).unwrap();
        let token = operation.cancellation();
        let result = save(
            library.state.clone(),
            SettingsPatch {
                expert_mode: Some(true),
                ..Default::default()
            },
            |_| panic!("No folder authorization"),
        )
        .await;
        let allowed = matches!(kind, OperationKind::Generation | OperationKind::Analysis);
        assert_eq!(result.is_ok(), allowed, "{kind:?}");
        assert_eq!(library.db.settings().unwrap().expert_mode, allowed);
        assert!(!token.is_cancelled());
        assert!(library.state.runtime.is_busy());
        library.assert_unchanged();
    }
}

#[tokio::test]
async fn mixed_settings_and_preference_write_failures_are_atomic() {
    let library = Library::new();
    let operation = library
        .state
        .runtime
        .try_begin(OperationKind::Generation)
        .unwrap();
    let before = serde_json::to_value(library.db.settings().unwrap()).unwrap();
    assert!(save(
        library.state.clone(),
        SettingsPatch {
            expert_mode: Some(true),
            timeout_minutes: Some(45.0),
            ..Default::default()
        },
        |_| Ok(())
    )
    .await
    .is_err());
    library.db.lock().execute_batch("CREATE TRIGGER reject_expert BEFORE INSERT ON settings WHEN NEW.key='expert_mode' BEGIN SELECT RAISE(ABORT,'injected failure'); END;").unwrap();
    assert!(save(
        library.state.clone(),
        SettingsPatch {
            expert_mode: Some(true),
            ..Default::default()
        },
        |_| Ok(())
    )
    .await
    .is_err());
    assert_eq!(
        serde_json::to_value(library.db.settings().unwrap()).unwrap(),
        before
    );
    assert!(!operation.cancellation().is_cancelled());
}

#[test]
fn preference_writes_and_queue_admission_have_a_single_order() {
    use std::sync::mpsc;
    for preference_first in [false, true] {
        let library = Library::new();
        library.db.set_expert_mode(true).unwrap();
        let state = library.state.clone();
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let first = std::thread::spawn(move || {
            if preference_first {
                state
                    .runtime
                    .update_preferences(|| {
                        state.db.set_expert_mode(false)?;
                        entered_tx.send(()).unwrap();
                        release_rx.recv().unwrap();
                        Ok(false)
                    })
                    .unwrap()
            } else {
                state
                    .runtime
                    .enqueue(|| {
                        let enabled = state.db.settings()?.expert_mode;
                        entered_tx.send(()).unwrap();
                        release_rx.recv().unwrap();
                        Ok(enabled)
                    })
                    .unwrap()
            }
        });
        entered_rx.recv().unwrap();
        let state = library.state.clone();
        let second = std::thread::spawn(move || {
            if preference_first {
                state
                    .runtime
                    .enqueue(|| Ok(state.db.settings()?.expert_mode))
                    .unwrap()
            } else {
                state
                    .runtime
                    .update_preferences(|| {
                        state.db.set_expert_mode(false)?;
                        Ok(false)
                    })
                    .unwrap()
            }
        });
        release_tx.send(()).unwrap();
        assert_eq!(first.join().unwrap(), !preference_first);
        assert!(!second.join().unwrap());
        assert!(!library.db.settings().unwrap().expert_mode);
    }
}

#[tokio::test]
async fn legacy_dit_patch_cannot_activate_an_advanced_profile_without_expert_mode() {
    let library = Library::new();
    let mut settings = library.db.settings().unwrap();
    settings.expert_mode = true;
    settings.lm_model = "acestep-5Hz-lm-0.6B-BF16.gguf".into();
    library.db.save_settings(&settings).unwrap();
    let before = serde_json::to_value(&settings).unwrap();
    let result = save(
        library.state.clone(),
        SettingsPatch {
            expert_mode: Some(false),
            dit: Some("standard".into()),
            ..Default::default()
        },
        |_| panic!("A restricted profile cannot authorize folders"),
    )
    .await;
    assert_eq!(result.unwrap_err().to_string(), "expert_mode_required");
    assert_eq!(
        serde_json::to_value(library.db.settings().unwrap()).unwrap(),
        before
    );
}

#[tokio::test]
async fn move_preserves_partial_import_metadata_and_moves_only_available_audio() {
    let library = Library::new();
    let missing = library
        .db
        .enqueue(&GenerateRequest {
            prompt: "Missing audio".into(),
            ..Default::default()
        })
        .unwrap()[0]
        .clone();
    library.db.claim_next().unwrap();
    library
        .db
        .finish(&missing, "missing.wav", &json!({"lyrics":"Keep lyrics"}))
        .unwrap();
    library
        .db
        .lock()
        .execute(
            "UPDATE main.songs SET audio_missing=1 WHERE id=?1",
            [&missing],
        )
        .unwrap();
    library
        .db
        .lock()
        .execute(
            "INSERT INTO song_masters(id,song_id,source,options,status,file,created_at)
             VALUES('lost',?1,'missing.wav','{}','done','lost.master.wav','2026-01-01')",
            [&missing],
        )
        .unwrap();
    let saved = save(
        library.state.clone(),
        SettingsPatch {
            songs_dir: Some(library.proposed.songs_dir.clone()),
            ..Default::default()
        },
        |_| Ok(()),
    )
    .await
    .unwrap();
    assert_eq!(saved.songs_dir, library.proposed.songs_dir);
    assert!(!library.original.exists());
    assert_eq!(
        std::fs::read(Path::new(&saved.songs_dir).join("saved.wav")).unwrap(),
        b"original audio"
    );
    assert!(!Path::new(&saved.songs_dir).join("missing.wav").exists());
    let song = library.db.song(&missing).unwrap();
    assert!(song.audio_missing);
    assert_eq!(song.result_meta.unwrap()["lyrics"], "Keep lyrics");
    assert!(song.path.is_none());
    assert!(library.db.master_ids().unwrap().is_empty());
}

#[tokio::test]
async fn the_last_phase_of_a_move_carries_the_complete_counts() {
    let library = Library::new();
    let last = Arc::new(std::sync::Mutex::new(None));
    let latest = last.clone();
    save_with_progress(
        library.state.clone(),
        SettingsPatch {
            songs_dir: Some(library.proposed.songs_dir.clone()),
            ..Default::default()
        },
        |_| Ok(()),
        move |progress| {
            latest.lock().unwrap().replace(progress);
        },
    )
    .await
    .unwrap();
    let last = last.lock().unwrap().take().unwrap();
    assert_eq!(last.phase, "committing");
    assert_eq!(last.copied_bytes, 14);
    assert_eq!((last.files, last.files > 0), (last.total_files, true));
}

#[tokio::test]
async fn move_reports_byte_progress_and_can_cancel_inside_a_file() {
    let library = Library::new();
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = events.clone();
    let runtime = library.state.runtime.clone();
    let result = save_with_progress(
        library.state.clone(),
        SettingsPatch {
            songs_dir: Some(library.proposed.songs_dir.clone()),
            ..Default::default()
        },
        |_| Ok(()),
        move |progress| {
            if progress.copied_bytes > 0 {
                runtime.cancel_configuration();
            }
            recorded.lock().unwrap().push(progress);
        },
    )
    .await;
    assert!(matches!(result, Err(Error::Cancelled)));
    library.assert_unchanged();
    let events = events.lock().unwrap();
    assert_eq!(events[0].phase, "copying");
    assert_eq!(events[0].total_bytes, 14);
    assert!(events.iter().any(|p| p.copied_bytes > 0));
}

#[tokio::test]
async fn cpu_decision_is_targeted_durable_and_editable_while_generating() {
    use crate::types::CpuIterationBehavior::{Ask, Continue, Limit30};
    let library = Library::new();
    assert_eq!(library.db.settings().unwrap().cpu_iteration_behavior, Ask);
    let legacy: Settings = serde_json::from_value(json!({})).unwrap();
    assert_eq!(legacy.cpu_iteration_behavior, Ask);
    let generation = library
        .state
        .runtime
        .try_begin(OperationKind::Generation)
        .unwrap();
    let original = library.db.settings().unwrap();
    for behavior in [Limit30, Continue, Ask] {
        let settings = save(
            library.state.clone(),
            SettingsPatch {
                cpu_iteration_behavior: Some(behavior),
                ..Default::default()
            },
            |_| panic!("Preference updates must not request folder access"),
        )
        .await
        .unwrap();
        assert_eq!(settings.cpu_iteration_behavior, behavior);
        assert_eq!(settings.songs_dir, original.songs_dir);
        assert_eq!(settings.lm_device, original.lm_device);
        assert_eq!(settings.timeout_minutes, original.timeout_minutes);
        assert!(library.state.runtime.is_busy());
        assert!(!generation.cancellation().is_cancelled());
        let reopened = Database::open(library.root.path()).unwrap();
        assert_eq!(
            reopened.settings().unwrap().cpu_iteration_behavior,
            behavior
        );
    }
    assert!(
        serde_json::from_value::<SettingsPatch>(json!({"cpu_iteration_behavior":"invalid"}))
            .is_err()
    );
}

#[tokio::test]
async fn combined_preferences_roll_back_atomically_on_storage_failure() {
    let library = Library::new();
    library.db.lock().execute_batch("CREATE TRIGGER reject_cpu BEFORE INSERT ON settings WHEN NEW.key='cpu_iteration_behavior' BEGIN SELECT RAISE(ABORT,'injected failure'); END;").unwrap();
    let before = serde_json::to_value(library.db.settings().unwrap()).unwrap();
    assert!(save(
        library.state.clone(),
        SettingsPatch {
            expert_mode: Some(true),
            cpu_iteration_behavior: Some(crate::types::CpuIterationBehavior::Continue),
            ..Default::default()
        },
        |_| panic!("No folder grant for preference-only changes")
    )
    .await
    .is_err());
    assert_eq!(
        serde_json::to_value(library.db.settings().unwrap()).unwrap(),
        before
    );
}

#[tokio::test]
async fn cpu_decision_can_be_saved_together_with_regular_settings() {
    let library = Library::new();
    let settings = save(
        library.state.clone(),
        SettingsPatch {
            timeout_minutes: Some(45.0),
            cpu_iteration_behavior: Some(crate::types::CpuIterationBehavior::Limit30),
            ..Default::default()
        },
        |_| Ok(()),
    )
    .await
    .unwrap();
    assert_eq!(settings.timeout_minutes, 45.0);
    assert_eq!(
        serde_json::to_value(settings.cpu_iteration_behavior).unwrap(),
        "limit_30"
    );
}

#[tokio::test]
async fn update_stream_follows_the_bundle_on_a_fresh_or_legacy_stable_installation() {
    let library = Library::new();
    let bundled = crate::updates::bundled_stream();
    assert_eq!(library.db.settings().unwrap().update_stream, bundled);
    library
        .db
        .lock()
        .execute(
            "INSERT INTO settings VALUES ('update_stream', '\"stable\"')",
            [],
        )
        .unwrap();
    save(
        library.state.clone(),
        SettingsPatch {
            timeout_minutes: Some(45.0),
            ..Default::default()
        },
        |_| Ok(()),
    )
    .await
    .unwrap();
    let reopened = Database::open(library.root.path()).unwrap();
    assert_eq!(reopened.settings().unwrap().update_stream, bundled);
    let stored: String = reopened
        .lock()
        .query_row(
            "SELECT value FROM settings WHERE key = 'update_stream'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(stored, "\"stable\"");
}

#[tokio::test]
async fn explicit_update_stream_survives_reopening_and_mixed_writes() {
    use crate::types::UpdateStream;

    let library = Library::new();
    let operation = library
        .state
        .runtime
        .try_begin(OperationKind::Generation)
        .unwrap();
    let result = save(
        library.state.clone(),
        SettingsPatch {
            update_stream: Some(UpdateStream::Stable),
            ..Default::default()
        },
        |_| panic!("Changing the update stream needs no folder authorization"),
    )
    .await
    .unwrap();
    assert_eq!(result.update_stream, UpdateStream::Stable);
    drop(operation);
    let reopened = Database::open(library.root.path()).unwrap();
    assert_eq!(
        reopened.settings().unwrap().update_stream,
        UpdateStream::Stable
    );

    let result = save(
        library.state.clone(),
        SettingsPatch {
            update_stream: Some(UpdateStream::Develop),
            timeout_minutes: Some(45.0),
            ..Default::default()
        },
        |_| Ok(()),
    )
    .await
    .unwrap();
    assert_eq!(result.update_stream, UpdateStream::Develop);
    assert_eq!(
        reopened.settings().unwrap().update_stream,
        UpdateStream::Develop
    );
    assert_eq!(reopened.settings().unwrap().timeout_minutes, 45.0);
}

#[test]
fn update_stream_preserves_legacy_preview_choices() {
    use crate::types::UpdateStream;

    let library = Library::new();
    for stream in [UpdateStream::Daily, UpdateStream::Develop] {
        library
            .db
            .lock()
            .execute(
                "INSERT OR REPLACE INTO settings VALUES ('update_stream', ?1)",
                [serde_json::to_string(&stream).unwrap()],
            )
            .unwrap();
        assert_eq!(library.db.settings().unwrap().update_stream, stream);
    }
}
