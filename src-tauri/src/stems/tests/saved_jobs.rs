use super::{
    engine, jobs, model, model_save_dir, native_fixture, project_management, state, OperationKind,
};
use rusqlite::params;
use serde_json::json;
use std::fs;

#[tokio::test]
async fn mega53_with_a_saved_native_preference() {
    check_saved_job("mvsep-mega-53", true, None).await;
}

#[tokio::test]
async fn custom_demucs_with_a_saved_native_preference() {
    check_saved_job("htdemucs", true, Some(4.0)).await;
}

#[tokio::test]
async fn standard_demucs_after_native_package_removal() {
    check_saved_job("htdemucs", false, None).await;
}

async fn check_saved_job(model_id: &str, keep_native: bool, segment: Option<f64>) {
    for torch in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let app = native_fixture(root);
        let profile = model::get(model_id).unwrap();
        let pin = profile.pin();
        let files = [&profile.artifact, &profile.configuration].map(|file| {
            let path = model_save_dir(root, file);
            fs::write(&path, b"fixture").unwrap();
            (path, file.sha256.to_owned())
        });
        crate::verification::mark_for_test(root, &files);
        app.db
            .lock()
            .execute(
                "INSERT INTO stem_models(model,repository,revision,active,installed_at,artifact)
             VALUES(?1,?2,?3,1,'2026-01-01',?4)",
                params![
                    pin.model,
                    pin.repository,
                    pin.revision,
                    serde_json::to_string(&profile.artifact.pinned()).unwrap()
                ],
            )
            .unwrap();

        // Older versions persisted the preference even for requests that could only run on PyTorch.
        let source = project_management::insert_source(&app, "song");
        let folder = root.join("stems/sources").join(&source);
        fs::create_dir_all(&folder).unwrap();
        // Stop the worker just after preflight, before it needs real weights or a subprocess.
        fs::write(folder.join("source.wav"), b"changed").unwrap();
        let id = project_management::insert_job(&app, &source, "queued", false, "2026");
        let request = json!({
            "source_id": source, "pin": pin, "name": "Legacy", "start": 0, "engine": "audio_cpp",
            "quality": "standard", "segment": segment, "outputs": [profile.vocals_role()],
            "overlap": if profile.is_mega53() { 0.5 } else { 0.25 }
        });
        app.db
            .lock()
            .execute(
                "UPDATE stem_jobs SET request=?1 WHERE id=?2",
                params![request.to_string(), id],
            )
            .unwrap();
        drop(app);

        let resources = root.join("resources");
        if !keep_native {
            fs::remove_dir_all(resources.join("engine/providers/audio.cpp")).unwrap();
        }
        if torch {
            engine::tests::install_runtime(root, &resources).await;
        }
        let app = state(root, resources);
        let stored = jobs::get(&app, &id).unwrap().request;
        let missing = if segment.is_some() {
            "stem_native_standard_only"
        } else {
            "stem_engine_missing"
        };
        let strict = if !torch {
            missing
        } else if segment.is_some() {
            "stem_native_engine_hint"
        } else {
            "stem_backend_unavailable"
        };
        assert_eq!(jobs::enqueue(&app, stored).unwrap_err().to_string(), strict);

        let op = app.runtime.begin(OperationKind::Generation).await.unwrap();
        assert!(
            matches!(app.db.claim_work().unwrap(), Some(jobs::Work::Separate(next)) if next == id)
        );
        op.start_song(&id);
        jobs::run(&app, &id, &op, || {}).await;
        drop(op);
        let job = jobs::get(&app, &id).unwrap();
        assert_eq!(
            job.error.as_deref(),
            Some(if torch {
                "stem_source_changed"
            } else {
                missing
            })
        );
        if torch {
            jobs::retry(&app, &id).unwrap();
            assert_eq!(jobs::get(&app, &id).unwrap().status, "queued");
        } else {
            assert_eq!(jobs::retry(&app, &id).unwrap_err().to_string(), missing);
            assert_eq!(jobs::get(&app, &id).unwrap().status, "error");
        }
    }
}
