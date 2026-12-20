use super::*;
use crate::{
    db::Database,
    mastering::Options,
    runtime::OperationKind,
    stems::{jobs::Work, model},
    types::{Settings, Song},
};
use std::sync::Arc;

const SONG: &str = "song";

/// A state without any model and with one finished song of two seconds.
fn studio(file: &str, audio: &[u8], resources: PathBuf) -> (tempfile::TempDir, Arc<AppState>) {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let songs = root.path().join("songs");
    std::fs::create_dir_all(&songs).unwrap();
    std::fs::write(songs.join(file), audio).unwrap();
    db.save_settings(&Settings {
        setup_complete: true,
        models_dir: root.path().join("models").to_string_lossy().into(),
        songs_dir: songs.to_string_lossy().into(),
        ..Settings::default()
    })
    .unwrap();
    db.lock()
        .execute(
            "INSERT INTO songs(id,group_id,created_at,status,title,caption,seed,params,file)
             VALUES(?1,'group','2026-01-01','done','Harbour','piano',7,'{}',?2)",
            [SONG, file],
        )
        .unwrap();
    let state = AppState::new(db, resources);
    state.restore_setup().unwrap();
    (root, Arc::new(state))
}

/// Two seconds of a quiet mono tone with 16 bit.
fn wav() -> Vec<u8> {
    let samples = (0..96_000).flat_map(|frame| {
        let angle = std::f64::consts::TAU * 220.0 * f64::from(frame) / 48_000.0;
        ((angle.sin() * 2_000.0) as i16).to_le_bytes()
    });
    let mut wav = b"RIFF\x24\xee\x02\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\xbb\0\0\x00\x77\x01\0\x02\0\x10\0data\x00\xee\x02\0".to_vec();
    wav.extend(samples);
    wav
}

/// Queue a master and let the worker step handle it. `stop` cancels it before it starts.
async fn process(state: &AppState, options: Options, stop: bool) -> Song {
    state.db.enqueue_master(SONG, options).unwrap();
    let Some(Work::Master(id)) = state.db.claim_work().unwrap() else {
        panic!("the master was not queued");
    };
    let operation = state
        .runtime
        .begin(OperationKind::Generation)
        .await
        .unwrap();
    operation.start_song(&id);
    if stop {
        operation.cancellation().cancel();
    }
    run(state, &id, &operation, || {}, |_, _| {}).await;
    state.db.song(SONG).unwrap()
}

fn way(song: &Song) -> Way {
    song.master.as_ref().unwrap().result.as_ref().unwrap().way
}

fn files(folder: &Path) -> usize {
    std::fs::read_dir(folder).unwrap().count()
}

#[tokio::test]
async fn the_job_stores_the_master_next_to_the_untouched_original() {
    let (root, state) = studio("song.wav", &wav(), PathBuf::new());
    let song = process(&state, Options::default(), false).await;
    assert_eq!(way(&song), Way::Stereo);
    assert!(song.listening_path().unwrap().ends_with(".master.wav"));
    let songs = root.path().join("songs");
    assert_eq!(std::fs::read(songs.join("song.wav")).unwrap(), wav());
    process(&state, Options::default(), false).await;
    assert_eq!(files(&songs), 2);
    assert_eq!(files(&root.path().join("stems/masters")), 0);
}

#[tokio::test]
async fn a_missing_separation_model_falls_back_to_the_stereo_mix() {
    let (_root, state) = studio("song.wav", &wav(), PathBuf::new());
    let options = Options {
        tracks: true,
        ..Options::default()
    };
    assert_eq!(way(&process(&state, options, false).await), Way::Fallback);
}

#[tokio::test]
async fn failed_and_cancelled_runs_keep_the_song_playable() {
    let (root, state) = studio("song.wav", b"not audio", PathBuf::new());
    let song = process(&state, Options::default(), false).await;
    assert_eq!(song.master.as_ref().unwrap().status, "error");
    assert_eq!(song.listening_path(), song.audio_path());
    std::fs::write(root.path().join("songs/song.wav"), wav()).unwrap();
    let song = process(&state, Options::default(), true).await;
    assert_eq!(song.master.unwrap().status, "cancelled");
    assert_eq!(files(&root.path().join("songs")), 1);
}

/// Install the pinned HTDemucs files of a folder like a finished download.
async fn install_separation_model(state: &AppState, files: &Path) {
    let profile = model::get("htdemucs").unwrap();
    let models = PathBuf::from(state.db.settings().unwrap().models_dir);
    for file in [&profile.artifact, &profile.configuration] {
        let pinned = file.pinned();
        std::fs::create_dir_all(pinned.folder(&models)).unwrap();
        std::fs::copy(files.join(file.file), pinned.path(&models)).unwrap();
    }
    let pin = profile.pin();
    state
        .db
        .lock()
        .execute(
            "INSERT INTO stem_models(model,repository,revision,active,installed_at,artifact)
             VALUES(?1,?2,?3,1,'2026-01-01',?4)",
            [
                &pin.model,
                &pin.repository,
                &pin.revision,
                &serde_json::to_string(&profile.artifact.pinned()).unwrap(),
            ],
        )
        .unwrap();
    model::verify(state, &pin, &CancellationToken::new())
        .await
        .unwrap();
}

/// `MUSIC_STEM_QA` holds the model files, `MUSIC_STEM_QA_RESOURCES` the packaged runtime.
#[tokio::test]
#[ignore = "requires the pinned HTDemucs weights and the packaged PyTorch runtime"]
async fn separated_tracks_are_made_once_and_kept_until_the_master_goes() {
    let fixture = |name: &str| PathBuf::from(std::env::var_os(name).unwrap());
    let (root, state) = studio("song.wav", &wav(), fixture("MUSIC_STEM_QA_RESOURCES"));
    install_separation_model(&state, &fixture("MUSIC_STEM_QA")).await;
    let mut options = Options {
        tracks: true,
        ..Options::default()
    };
    let song = process(&state, options, false).await;
    let log = std::fs::read_to_string(root.path().join("logs/stem-separation.log"));
    assert_eq!(way(&song), Way::Tracks, "{log:?}");
    let master = song.master.unwrap().id;
    let kept = root.path().join("stems/masters").join(&master);
    assert_eq!(files(&kept), 4);
    let separated = kept
        .join("drums.wav")
        .metadata()
        .unwrap()
        .modified()
        .unwrap();
    options.mix.other = -3.0;
    assert_eq!(way(&process(&state, options, false).await), Way::Tracks);
    let reused = kept
        .join("drums.wav")
        .metadata()
        .unwrap()
        .modified()
        .unwrap();
    assert_eq!(separated, reused);
    state.db.remove_master(SONG, &master).unwrap();
    separation::discard_unused(&state.db).unwrap();
    assert!(!kept.exists());
}
