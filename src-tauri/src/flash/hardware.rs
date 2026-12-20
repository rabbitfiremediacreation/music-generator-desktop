//! Acceptance with the real model. Runs only by hand and never creates a license decision itself.
//! Unix only, because this project has Tauri's test app only there.
use super::{consent, runtime, Layout, PROVIDER};
use crate::{catalog, db::Database, state::AppState, types::GenerateRequest, types::Song};
use std::{path::PathBuf, sync::Arc, time::Duration};
use tokio_util::sync::CancellationToken;

const LIMIT: Duration = Duration::from_secs(30 * 60);

fn variable(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("Set {name}"))
}

async fn until_finished(state: &AppState, id: &str) -> Song {
    tokio::time::timeout(LIMIT, async {
        loop {
            let song = state.db.song(id).unwrap();
            assert_ne!(song.status, "error", "{:?}", song.message);
            if song.status == "done" {
                return song;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    })
    .await
    .expect("The song did not finish in time")
}

/// FLASH_QA_ROOT is a folder whose `data/flash/consent.json` holds the decision of the person testing.
/// FLASH_QA_REQUEST is a JSON generation request.
#[tokio::test]
#[ignore = "needs the tester's own license decision, about 11 GB of downloads and suitable hardware"]
async fn a_song_from_the_real_model_reaches_the_library() {
    let root = PathBuf::from(variable("FLASH_QA_ROOT"));
    let request: GenerateRequest = serde_json::from_str(&variable("FLASH_QA_REQUEST")).unwrap();
    let data = root.join("data");
    consent::ensure(PROVIDER, &data).expect("The tester has not accepted the license");

    let db = Database::open(&data).unwrap();
    let selection = catalog::Selection {
        provider: PROVIDER.into(),
        synthesis: variable("FLASH_QA_VARIANT"),
        language: String::new(),
    };
    let mut settings = db.settings().unwrap();
    settings.setup_complete = true;
    settings.expert_mode = true;
    settings.models_dir = root.join("models").to_string_lossy().into();
    settings.songs_dir = root.join("songs").to_string_lossy().into();
    std::fs::create_dir_all(&settings.songs_dir).unwrap();
    db.save_settings(&settings).unwrap();

    let cancel = CancellationToken::new();
    runtime::install(&data, &cancel, |_| {}).await.unwrap();
    println!(
        "Runtime ready in {}",
        Layout::new(&data).runtime().display()
    );
    catalog::install_profile(&catalog::catalog(), &db, &selection, &cancel, |_| {})
        .await
        .unwrap();
    println!("Model files verified");

    let state = Arc::new(AppState::new(db, root.join("resources")));
    assert!(state.restore_setup().unwrap());
    let app = tauri::test::mock_app();
    let worker = tokio::spawn(crate::jobs::worker(state.clone(), app.handle().clone()));
    let started = std::time::Instant::now();
    let id = crate::admission::generate(&state, request)
        .unwrap()
        .remove(0);
    let song = until_finished(&state, &id).await;
    let elapsed = started.elapsed().as_secs_f64();

    assert_eq!(song.engine.as_deref(), Some(PROVIDER));
    let file = PathBuf::from(&settings.songs_dir).join(song.file.unwrap());
    let seconds = crate::audio_facts::duration(&std::fs::read(&file).unwrap()).unwrap();
    assert!(seconds > 0.0);
    println!(
        "{seconds:.1} s of audio in {elapsed:.1} s including model start: {}",
        file.display()
    );
    println!(
        "{}",
        serde_json::to_string_pretty(&song.result_meta).unwrap()
    );
    state.begin_shutdown();
    state.flash.stop();
    tokio::time::timeout(Duration::from_secs(10), worker)
        .await
        .unwrap()
        .unwrap();
}

/// The profile FLASH_QA_ROOT, which the app used before, with its license decision.
fn used_profile() -> Arc<AppState> {
    let data = PathBuf::from(variable("FLASH_QA_ROOT")).join("data");
    consent::ensure(PROVIDER, &data).expect("The tester has not accepted the license");
    let resources = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources");
    let state = Arc::new(AppState::new(Database::open(&data).unwrap(), resources));
    assert!(state.restore_setup().unwrap());
    state
}

/// FLASH_QA_SONG is a song of the profile and FLASH_QA_STEPS its new quality.
#[tokio::test]
#[ignore = "needs a profile with an accepted license, its model files and a finished song"]
async fn a_finished_song_gets_another_quality() {
    let (id, steps) = (
        variable("FLASH_QA_SONG"),
        variable("FLASH_QA_STEPS").parse().unwrap(),
    );
    let state = used_profile();
    let before = state.db.song(&id).unwrap();
    let app = tauri::test::mock_app();
    let worker = tokio::spawn(crate::jobs::worker(state.clone(), app.handle().clone()));

    let started = std::time::Instant::now();
    crate::admission::rerender(&state, &id, steps).unwrap();
    let after = until_rendered(&state, &id, steps).await;
    println!(
        "{steps} steps in {:.1} s including model start",
        started.elapsed().as_secs_f64()
    );

    assert_ne!(after.file, before.file);
    assert_eq!(after.params["inference_steps"], steps);
    assert_eq!(
        after.result_meta.as_ref().unwrap()["flash"]["streaming"],
        false
    );
    let songs = PathBuf::from(state.db.settings().unwrap().songs_dir);
    for song in [&before, &after] {
        let file = songs.join(song.file.as_ref().unwrap());
        let seconds = crate::audio_facts::duration(&std::fs::read(&file).unwrap()).unwrap();
        println!("{seconds:.2} s: {}", file.display());
    }
    let original = before.params["inference_steps"].as_u64().unwrap() as u32;
    state.db.select_rendition(&id, original).unwrap();
    assert_eq!(state.db.song(&id).unwrap().file, before.file);
    state.db.select_rendition(&id, steps).unwrap();
    assert_eq!(state.db.song(&id).unwrap().file, after.file);

    state.begin_shutdown();
    state.flash.stop();
    tokio::time::timeout(Duration::from_secs(10), worker)
        .await
        .unwrap()
        .unwrap();
}

/// Cancel a rendition while its sound is computed. The engine has to be free soon after, and the
/// song stays as it was. Uses the same variables; the quality may not exist yet.
#[tokio::test]
#[ignore = "needs a profile with an accepted license, its model files and a finished song"]
async fn a_cancelled_quality_frees_the_engine() {
    let (id, steps) = (
        variable("FLASH_QA_SONG"),
        variable("FLASH_QA_STEPS").parse().unwrap(),
    );
    let state = used_profile();
    let before = state.db.song(&id).unwrap();
    let app = tauri::test::mock_app();
    let worker = tokio::spawn(crate::jobs::worker(state.clone(), app.handle().clone()));
    crate::admission::rerender(&state, &id, steps).unwrap();
    let rendering = tokio::time::timeout(LIMIT, async {
        loop {
            match state.runtime.progress() {
                Some(update) if update.progress.phase == "dit" => return update.job_id,
                _ => tokio::time::sleep(Duration::from_millis(200)).await,
            }
        }
    });
    let rendition = rendering.await.expect("The rendering did not start");
    tokio::time::sleep(Duration::from_secs(5)).await;

    let cancelled = std::time::Instant::now();
    let cancel = || state.db.cancel_rendition(&rendition);
    assert!(state.runtime.cancel_song(&rendition, cancel).unwrap());
    while state.runtime.progress().is_some() {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    println!(
        "Free after {:.1} s, service still running: {}",
        cancelled.elapsed().as_secs_f64(),
        state.flash.service.is_alive()
    );
    assert!(cancelled.elapsed() < Duration::from_secs(15));
    assert_eq!(state.db.song(&id).unwrap().file, before.file);

    state.begin_shutdown();
    state.flash.stop();
    tokio::time::timeout(Duration::from_secs(10), worker)
        .await
        .unwrap()
        .unwrap();
}

/// Wait for the rendition and print what the interface would show meanwhile.
async fn until_rendered(state: &AppState, id: &str, steps: u32) -> Song {
    let mut shown = 0;
    tokio::time::timeout(LIMIT, async {
        loop {
            if let Some(update) = state.runtime.progress() {
                let seconds = update.progress.elapsed_seconds;
                if seconds >= shown + 5 {
                    shown = seconds;
                    println!(
                        "{} %, {:?} s left: {}",
                        update.overall_percent,
                        update.estimated_remaining_seconds,
                        update.progress.message()
                    );
                }
            }
            let song = state.db.song(id).unwrap();
            let rendition = song.renditions.iter().find(|item| item.steps == steps);
            let rendition = rendition.expect("The rendition is missing");
            assert_ne!(rendition.status, "error", "{:?}", rendition.error);
            if rendition.status == "done" {
                return song;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    })
    .await
    .expect("The rendition did not finish in time")
}
