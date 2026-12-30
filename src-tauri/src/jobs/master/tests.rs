use super::*;
use crate::{
    db::Database,
    mastering::{requests, Options, Style},
    runtime::OperationKind,
    stems::{
        jobs::Work,
        model,
        wave::{header, WaveFormat},
    },
    types::{Settings, Song},
};
use serde_json::json;
use sha2::Digest;
use std::{io::Write, sync::Arc};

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
            "INSERT INTO main.songs(id,group_id,created_at,status,title,caption,seed,params,file)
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
async fn the_result_names_the_style_the_app_detected() {
    let (_root, state) = studio("song.wav", &wav(), PathBuf::new());
    state
        .db
        .lock()
        .execute(
            "UPDATE main.songs SET params='{\"style\":\"boom bap hip hop\"}' WHERE id=?1",
            [SONG],
        )
        .unwrap();
    let style = |song: &Song| {
        let master = song.master.as_ref().unwrap();
        (
            master.options.style,
            master.result.as_ref().unwrap().options.style,
        )
    };
    let detected = process(&state, Options::default(), false).await;
    assert_eq!(style(&detected), (None, Some(Style::HipHop)));
    let chosen = Options {
        style: Some(Style::Acoustic),
        ..Options::default()
    };
    let chosen = process(&state, chosen, false).await;
    assert_eq!(
        style(&chosen),
        (Some(Style::Acoustic), Some(Style::Acoustic))
    );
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

/// Four quiet tracks with the length that `frames` describes at the rate of the model.
fn write_tracks(folder: &Path, frames: u64) {
    std::fs::create_dir_all(folder).unwrap();
    for role in model::get("htdemucs").unwrap().roles {
        let mut file = std::fs::File::create(folder.join(format!("{role}.wav"))).unwrap();
        header(&mut file, WaveFormat::Float32, frames, model::RATE, 2).unwrap();
        file.write_all(&vec![0; frames as usize * 8]).unwrap();
    }
}

const TRACK_FRAMES: u64 = 88_200;

/// A finished separation of the song in the stem mixer.
fn project(root: &Path, state: &AppState) -> PathBuf {
    let id = crate::types::id();
    let hash = format!("{:x}", sha2::Sha256::digest(wav()));
    let source = json!({"id": id, "song_id": SONG, "name": "Harbour", "hash": hash, "extension": "wav", "decoded": false,
        "audio": {"rate": 48_000, "channels": 1, "frames": 96_000, "peaks": []}});
    let request = json!({"pin": {"model": "htdemucs"}});
    let result = json!({"rate": 44_100, "channels": 2, "frames": TRACK_FRAMES, "source_start_frame": 0,
        "source_frames": 96_000, "roles": [], "engine": "Demucs", "engine_version": "", "architecture": "",
        "backend": "cpu", "weights_sha256": "", "expected_roles": [], "original_peak": 0, "track_peaks": []});
    let con = state.db.lock();
    con.execute(
        "INSERT INTO stem_sources(id,song_id,data) VALUES(?1,?2,?3)",
        [&id, SONG, &source.to_string()],
    )
    .unwrap();
    con.execute(
        "INSERT INTO stem_jobs(id,source_id,request,status,phase,created_at,result)
         VALUES(?1,?1,?2,'done','done','2026-01-01',?3)",
        [&id, &request.to_string(), &result.to_string()],
    )
    .unwrap();
    let folder = root.join("stems/projects").join(id);
    write_tracks(&folder, TRACK_FRAMES);
    folder
}

const WITH_TRACKS: Options = Options {
    preset: crate::mastering::Preset::Balanced,
    style: None,
    curve: None,
    style_amount: crate::mastering::Amount(50),
    low_end: crate::mastering::Amount(50),
    dynamic_eq: crate::mastering::DynamicEq::OFF,
    exciter: None,
    transients: crate::mastering::Transients::NEUTRAL,
    fade_out: None,
    spectral: crate::mastering::Spectral::Off,
    maximizer: crate::mastering::Maximizer::Off,
    loudness: crate::mastering::LoudnessTarget::Preset,
    tiktok: crate::mastering::TikTok::Off,
    tracks: true,
    mix: crate::mastering::Mix {
        vocals: 0.0,
        drums: 0.0,
        bass: 0.0,
        other: 0.0,
    },
    treatment: crate::mastering::Treatment::AUTOMATIC,
    instrumental: false,
};

#[tokio::test]
async fn live_preview_reads_moved_project_tracks_only_when_requested() {
    use crate::{mastering::song_tracks, media_folder};
    use std::io::Read;

    let (root, state) = studio("song.wav", &wav(), PathBuf::new());
    let project = project(root.path(), &state);
    let drive = tempfile::tempdir().unwrap();
    let request = media_folder::Request {
        media_dir: drive.path().to_string_lossy().into(),
    };
    media_folder::change(state.clone(), request, |_| Ok(()), |_| {})
        .await
        .unwrap();
    assert!(!project.join("bass.wav").exists());
    for include_tracks in [false, true] {
        let stems = state.db.media().unwrap().stems();
        let file = song_tracks::with_song(
            &state,
            SONG,
            include_tracks,
            CancellationToken::new(),
            move |_, tracks, workspace, _| {
                assert!(workspace.starts_with(stems));
                Ok(tracks
                    .map(|path| std::fs::File::open(path.join("bass.wav")))
                    .transpose()?)
            },
        )
        .await
        .unwrap();
        assert_eq!(file.is_some(), include_tracks);
        if let Some(mut file) = file {
            let mut header = [0; 4];
            file.read_exact(&mut header).unwrap();
            assert_eq!(&header, b"RIFF");
        }
    }
}

#[tokio::test]
async fn tracks_of_a_project_survive_its_removal() {
    let (root, state) = studio("song.wav", &wav(), PathBuf::new());
    let folder = project(root.path(), &state);
    assert_eq!(way(&process(&state, WITH_TRACKS, false).await), Way::Tracks);
    state
        .db
        .lock()
        .execute("DELETE FROM stem_jobs", [])
        .unwrap();
    std::fs::remove_dir_all(folder).unwrap();
    assert_eq!(way(&process(&state, WITH_TRACKS, false).await), Way::Tracks);
}

#[tokio::test]
async fn damaged_tracks_are_never_used() {
    let (root, state) = studio("song.wav", &wav(), PathBuf::new());
    let folder = project(root.path(), &state);
    assert_eq!(way(&process(&state, WITH_TRACKS, false).await), Way::Tracks);
    let id = state.db.song(SONG).unwrap().master.unwrap().id;
    let kept = root.path().join("stems/masters").join(id);
    std::fs::remove_file(kept.join("bass.wav")).unwrap();
    assert_eq!(way(&process(&state, WITH_TRACKS, false).await), Way::Tracks);
    assert_eq!(files(&kept), 4);
    let damage: [&dyn Fn(); 3] = [
        &|| std::fs::remove_file(folder.join("bass.wav")).unwrap(),
        &|| std::fs::write(folder.join("bass.wav"), b"not audio").unwrap(),
        &|| write_tracks(&folder, TRACK_FRAMES - 1),
    ];
    for damage in damage {
        damage();
        std::fs::remove_dir_all(&kept).unwrap();
        let song = process(&state, WITH_TRACKS, false).await;
        assert_eq!(way(&song), Way::Fallback);
        assert!(song.listening_path().unwrap().ends_with(".wav"));
        std::fs::create_dir_all(&kept).unwrap();
    }
}

/// Ask for a master like the dialog, on a computer without any separation engine.
async fn request(state: &AppState, options: Options) -> std::result::Result<(), String> {
    requests::start(state, SONG, options)
        .await
        .map_err(|error| error.to_string())
}

fn missing_engine() -> std::result::Result<(), String> {
    Err("stem_engine_missing".into())
}

#[tokio::test]
async fn existing_tracks_are_enough_without_a_separation_engine() {
    let (root, state) = studio("song.wav", &wav(), PathBuf::new());
    assert_eq!(request(&state, WITH_TRACKS).await, missing_engine());
    let folder = project(root.path(), &state);
    assert_eq!(request(&state, WITH_TRACKS).await, Ok(()));
    let master = state.db.song(SONG).unwrap().master.unwrap().id;
    requests::cancel(&state, &master).unwrap();
    assert_eq!(way(&process(&state, WITH_TRACKS, false).await), Way::Tracks);

    let sql = "DELETE FROM stem_jobs";
    state.db.lock().execute(sql, []).unwrap();
    std::fs::remove_dir_all(folder).unwrap();
    assert_eq!(request(&state, WITH_TRACKS).await, Ok(()), "kept tracks");
    requests::cancel(&state, &master).unwrap();
    requests::remove(&state, SONG, &master).unwrap();
    assert_eq!(request(&state, WITH_TRACKS).await, missing_engine());
}

#[tokio::test]
async fn tracks_that_do_not_belong_to_the_whole_active_file_are_refused() {
    type Change = fn(&Path, &AppState, &Path);
    let changes: [(&str, Change); 3] = [
        ("another quality", |root, state, _| {
            let mut other = wav();
            *other.last_mut().unwrap() ^= 1;
            std::fs::write(root.join("songs/other.wav"), other).unwrap();
            let sql = "UPDATE main.songs SET file='other.wav'";
            state.db.lock().execute(sql, []).unwrap();
        }),
        ("a preview of one second", |_, state, folder| {
            write_tracks(folder, TRACK_FRAMES / 2);
            let sql = "UPDATE stem_jobs SET request=json_set(request,'$.preview',json('true')),
                 result=json_set(result,'$.source_frames',48000,'$.frames',44100)";
            state.db.lock().execute(sql, []).unwrap();
        }),
        ("a missing track", |_, _, folder| {
            std::fs::remove_file(folder.join("bass.wav")).unwrap();
        }),
    ];
    for (name, change) in changes {
        let (root, state) = studio("song.wav", &wav(), PathBuf::new());
        let folder = project(root.path(), &state);
        change(root.path(), &state, &folder);
        let refused = request(&state, WITH_TRACKS).await;
        assert_eq!(refused, missing_engine(), "{name}");
        let stereo = request(&state, Options::default()).await;
        assert_eq!(stereo, Ok(()), "{name}");
    }
}

#[tokio::test]
async fn tracks_lost_in_the_queue_are_explained_and_cost_no_other_song_its_tracks() {
    let (root, state) = studio("song.wav", &wav(), PathBuf::new());
    let folder = project(root.path(), &state);
    let others = root.path().join("stems/masters").join(crate::types::id());
    write_tracks(&others, TRACK_FRAMES);
    assert_eq!(request(&state, WITH_TRACKS).await, Ok(()));
    let master = state.db.song(SONG).unwrap().master.unwrap().id;
    requests::cancel(&state, &master).unwrap();
    std::fs::remove_dir_all(folder).unwrap();
    let song = process(&state, WITH_TRACKS, false).await;
    let master = song.master.unwrap();
    let result = master.result.unwrap();
    assert!(master.options.tracks && result.options.tracks);
    assert_eq!(result.way, Way::Fallback);
    assert_eq!(result.fallback.as_deref(), Some("stem_engine_missing"));
    assert_eq!(files(&others), 4);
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
#[ignore = "requires the pinned HTDemucs weights and a packaged separation engine"]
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
