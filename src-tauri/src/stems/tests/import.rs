mod formats;

use super::{project_management::insert_job, state};
use crate::{
    audio_export::AudioFormat,
    audio_import::MAX_AUDIO_BYTES,
    error::Error,
    mastering::audio::Source,
    runtime::OperationKind,
    state::AppState,
    stems::{engine, export, jobs, layer, mix, resample, source, wave},
};
use rusqlite::params;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use tokio_util::sync::CancellationToken;

fn impulse(rate: u32, channels: u16, frames: u64, index: u64) -> Vec<u8> {
    let mut wav = Vec::new();
    wave::header(&mut wav, wave::WaveFormat::Float32, frames, rate, channels).unwrap();
    for frame in 0..frames {
        for channel in 0..channels {
            let value = match (frame == index, channel) {
                (true, 0) => 0.25_f32,
                (true, _) => -0.5,
                _ => 0.0,
            };
            wav.extend(value.to_le_bytes());
        }
    }
    wav
}

fn project(app: &AppState, source: &str, frames: u64) -> String {
    let id = insert_job(app, source, "done", false, "2026-01-01");
    app.db.lock().execute(
        "UPDATE stem_jobs SET result=json_set(result,'$.frames',?1,'$.source_frames',?1) WHERE id=?2",
        params![frames, id],
    ).unwrap();
    id
}

/// Add a finished song with this audio to the library.
fn library_song(app: &AppState, bytes: &[u8]) -> std::path::PathBuf {
    let path = app.db.root.join("songs/take.wav");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, bytes).unwrap();
    app.db
        .lock()
        .execute(
            "INSERT INTO main.songs(id,group_id,created_at,status,caption,seed,params,file)
         VALUES('song','group','2026-01-01','done','Take',7,'{}','take.wav')",
            [],
        )
        .unwrap();
    path
}

#[tokio::test]
async fn a_song_in_the_trash_is_no_source_but_its_project_keeps_working() {
    let root = tempfile::tempdir().unwrap();
    let app = state(root.path(), Default::default());
    let bytes = impulse(44100, 2, 3, 1);
    let path = library_song(&app, &bytes);
    let source = source::song(&app, "song").await.unwrap();
    let id = project(&app, &source.id, 3);

    app.db.trash_song("song").unwrap();
    let error = source::song(&app, "song").await.err().unwrap();
    assert_eq!(error.to_string(), "Song not found");
    crate::stems::discard_leftovers(&app.db).unwrap();
    let original = source.original(&app.db.media().unwrap()).unwrap();
    assert_eq!(fs::read(&original).unwrap(), bytes);
    let role = layer::import(&app, &id, &path, "Take.wav")
        .await
        .unwrap()
        .role;
    assert!(layer::path(&app, &id, &role).unwrap().is_file());

    app.db.restore_song("song").unwrap();
    assert_eq!(source::song(&app, "song").await.unwrap().id, source.id);
    app.db.trash_song("song").unwrap();
    app.db.purge_songs(&["song".into()]).unwrap();
    crate::stems::discard_leftovers(&app.db).unwrap();
    assert!(!path.exists());
    assert_eq!(fs::read(&original).unwrap(), bytes);
    assert!(layer::path(&app, &id, &role).unwrap().is_file());
}

#[tokio::test]
async fn library_file_and_upload_share_the_original_and_peak_boundaries() {
    let root = tempfile::tempdir().unwrap();
    let app = state(root.path(), Default::default());
    let bytes = impulse(44100, 2, 3, 1);
    let path = library_song(&app, &bytes);
    let cancel = CancellationToken::new();
    let song = source::song(&app, "song").await.unwrap();
    assert_eq!(source::song(&app, "song").await.unwrap().id, song.id);
    let file = source::snapshot(&app, &path, "Take", None, &cancel)
        .await
        .unwrap();
    let upload = source::upload(&app, "Take.WAV", bytes.clone())
        .await
        .unwrap();
    for item in [song, file, upload] {
        assert_eq!(item.hash, format!("{:x}", Sha256::digest(&bytes)));
        assert_eq!(
            fs::read(item.original(&app.db.media().unwrap()).unwrap()).unwrap(),
            bytes
        );
        let info = item.audio;
        assert_eq!((info.rate, info.channels, info.frames), (44100, 2, 3));
        let mut peaks = vec![0.0; 160];
        peaks[106] = 0.5;
        assert_eq!(info.peaks, peaks);
    }
}

#[tokio::test]
async fn compressed_sources_and_layers_decode_without_a_separation_runtime() {
    let root = tempfile::tempdir().unwrap();
    let app = state(root.path(), Default::default());
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/analysis");
    for (name, rate, channels, frames) in [
        ("impulse.mp3", 48000, 1, 19200),
        ("tone.flac", 44100, 2, 22050),
        ("tone-vorbis.ogg", 44100, 2, 22080),
        ("tone-opus.ogg", 48000, 1, 24000),
        ("tone-alac.m4a", 44100, 2, 22050),
        ("tone-aac.m4a", 44100, 1, 0),
    ] {
        let path = dir.join(name);
        let bytes = fs::read(&path).unwrap();
        let item = source::upload(&app, name, bytes.clone()).await.unwrap();
        assert_eq!(item.hash, format!("{:x}", Sha256::digest(&bytes)));
        let info = &item.audio;
        assert_eq!((info.rate, info.channels), (rate, channels), "{name}");
        if frames > 0 {
            assert_eq!(info.frames, frames, "{name}");
        } else {
            assert!((info.seconds() - 0.5).abs() < 0.05);
        }
        assert_eq!(info.peaks.len(), 160);
        assert!(info.peaks.iter().any(|peak| *peak > 0.05), "{name}");
        let id = project(&app, &item.id, 26000);
        let role = layer::import(&app, &id, &path, name).await.unwrap().role;
        let output = Source::read_all(&layer::path(&app, &id, &role).unwrap()).unwrap();
        assert_eq!(output.len(), 26000);
        assert!(
            output[resample::project_frames(info.frames, rate) as usize..]
                .iter()
                .all(|pair| *pair == [0.0; 2])
        );
        if name == "impulse.mp3" {
            assert_eq!(loudest(&output), 11025);
        }
    }
}

fn loudest(audio: &[[f64; 2]]) -> usize {
    audio
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a[0].abs().total_cmp(&b[0].abs()))
        .unwrap()
        .0
}

#[test]
fn the_selected_range_starts_at_zero_and_never_uses_samples_outside_it() {
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("original.wav");
    let output = root.path().join("selection.wav");
    let mut bytes = impulse(48000, 1, 5000, 2560);
    let tail = bytes.len() - (5000 - 4961) * 4;
    bytes[tail..tail + 4].copy_from_slice(&1.0_f32.to_le_bytes());
    fs::write(&input, bytes).unwrap();
    let mut source = Source::open(&input).unwrap();
    let cancel = CancellationToken::new();
    resample::align_source(&mut source, 160..4961, &output, 4500, &cancel).unwrap();
    let audio = Source::read_all(&output).unwrap();
    assert_eq!(loudest(&audio), 2205);
    assert!(audio[4300..].iter().all(|pair| *pair == [0.0; 2]));
    assert!(audio.iter().all(|pair| pair[0] == pair[1]));
    assert_eq!(resample::project_frames(4801, 48000), 4411);
    assert!(resample::align_source(&mut source, 0..5001, &output, 5000, &cancel).is_err());
    cancel.cancel();
    assert!(matches!(
        resample::align_source(&mut source, 0..5000, &output, 5000, &cancel),
        Err(Error::Cancelled)
    ));
}

#[tokio::test]
async fn reopen_add_replace_save_and_export_without_a_runtime() {
    let root = tempfile::tempdir().unwrap();
    let open = || state(root.path(), Default::default());
    let app = open();
    let initial = source::upload(&app, "original.wav", impulse(44100, 2, 9000, 0))
        .await
        .unwrap();
    let id = project(&app, &initial.id, 9000);
    drop(app);

    let app = open();
    assert!(!engine::installed(&app));
    let job = jobs::get(&app, &id).unwrap();
    let mut mix = mix::Mix::defaults(job.complete().unwrap());
    assert_eq!(
        jobs::enqueue(&app, job.request).unwrap_err().to_string(),
        "stem_engine_missing"
    );
    assert_eq!(jobs::list(&app, None, None, None, 0).unwrap().len(), 1);
    let path = root.path().join("take.wav");
    fs::write(&path, impulse(44100, 2, 9000, 4200)).unwrap();
    let add = layer::import(&app, &id, &path, "Take").await.unwrap();
    mix.tracks.push(mix::Track::new(&add.role));
    fs::write(&path, impulse(48000, 1, 4800, 2400)).unwrap();
    let replace = layer::import(&app, &id, &path, "Replacement")
        .await
        .unwrap();
    mix.tracks[0].replacement = Some(replace.role.clone());
    let version = mix::save(&app, &id, None, "Two takes", mix).unwrap();
    drop(app);

    let app = open();
    let mix = mix::load(&app, &id, &version.id).unwrap();
    assert_eq!(mix.tracks[0].replacement, Some(replace.role));
    assert_eq!(mix.tracks[1].role, add.role);
    let request = export::Request {
        project_id: id,
        kind: export::Kind::Mix,
        mix,
        selected: Vec::new(),
        format: AudioFormat::Wav,
        wav_format: wave::WaveFormat::Float32,
        sample_rate: None,
        channels: None,
        keep_position: false,
        include_original: false,
        include_mix: false,
    };
    let export = export::start(&app, request).unwrap();
    let operation = app.runtime.begin(OperationKind::Generation).await.unwrap();
    assert!(matches!(
        app.db.claim_work().unwrap(),
        Some(jobs::Work::Export(_))
    ));
    operation.start_song(&export);
    jobs::run_export(&app, &export, &operation, || {}).await;
    let output = Source::read_all(&export::path(&app, &export, 0).unwrap()).unwrap();
    assert_eq!(output.len(), 9000);
    assert_eq!(output[0], [0.0; 2]);
    assert_eq!(loudest(&output[..4100]), 2205);
    assert_eq!(output[2205][0], output[2205][1]);
    assert_eq!(output[4200], [0.25, -0.5]);
    assert!(output[4410..].iter().all(|pair| *pair == [0.0; 2]));
    assert!(!engine::installed(&app));
    assert!(!root.path().join("logs/stem-separation.log").exists());
}

#[tokio::test]
async fn invalid_or_cancelled_imports_leave_no_partial_assets() {
    let root = tempfile::tempdir().unwrap();
    let app = state(root.path(), Default::default());
    let initial = source::upload(&app, "original.wav", impulse(44100, 1, 8, 0))
        .await
        .unwrap();
    let id = project(&app, &initial.id, 8);
    let path = root.path().join("take.wav");
    let mut invalid = impulse(44100, 1, 8, 0);
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let start = invalid.len() - 4;
        invalid[start..].copy_from_slice(&value.to_le_bytes());
        fs::write(&path, &invalid).unwrap();
        assert!(layer::import(&app, &id, &path, "Take").await.is_err());
    }
    for (bytes, code) in [
        (impulse(44100, 2, 9, 0), "stem_layer_length"),
        (impulse(7999, 1, 1, 0), "stem_source_decode"),
        (impulse(44100, 3, 8, 0), "stem_source_decode"),
        (b"RIFF".to_vec(), "stem_source_decode"),
    ] {
        fs::write(&path, bytes).unwrap();
        let err = layer::import(&app, &id, &path, "Take").await.err().unwrap();
        assert_eq!(err.to_string(), code);
    }
    fs::File::create(&path)
        .unwrap()
        .set_len(MAX_AUDIO_BYTES as u64 + 1)
        .unwrap();
    let err = layer::import(&app, &id, &path, "Take").await.err().unwrap();
    assert_eq!(err.to_string(), "audio_size");
    fs::write(&path, impulse(44100, 1, 4, 0)).unwrap();
    let cancel = CancellationToken::new();
    cancel.cancel();
    assert!(matches!(
        source::snapshot(&app, &path, "Take", None, &cancel).await,
        Err(Error::Cancelled)
    ));
    let counts: (u32,u32,u32) = app.db.lock().query_row(
        "SELECT (SELECT COUNT(*) FROM stem_sources), (SELECT COUNT(*) FROM stem_layers), (SELECT COUNT(*) FROM stem_jobs)",
        [], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)),
    ).unwrap();
    assert_eq!(counts, (1, 0, 1));
    let folder = app.db.media().unwrap().stems();
    assert_eq!(fs::read_dir(folder.join("sources")).unwrap().count(), 1);
    assert_eq!(fs::read_dir(folder.join("layers")).unwrap().count(), 0);
}

#[cfg(unix)]
#[tokio::test]
async fn source_staging_rejects_a_redirected_media_subfolder() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let app = state(root.path(), Default::default());
    let stems = app.db.media().unwrap().stems();
    fs::create_dir_all(&stems).unwrap();
    std::os::unix::fs::symlink(outside.path(), stems.join("sources")).unwrap();
    let result = source::upload(&app, "take.wav", impulse(44100, 1, 8, 0)).await;
    assert!(matches!(result, Err(Error::Message(code)) if code == "stem_asset_missing"));
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
}

#[test]
fn native_separation_decodes_only_the_requested_project_interval() {
    let dir = tempfile::tempdir().unwrap();
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/analysis/impulse.mp3");
    let output = dir.path().join("input.wav");
    let cancel = CancellationToken::new();
    source::project_audio(&input, 48000, 4800..16800, &output, 11025, &cancel).unwrap();
    let audio = Source::read_all(&output).unwrap();
    assert_eq!(audio.len(), 11025);
    assert_eq!(loudest(&audio), 6615);
    assert!(audio.iter().all(|pair| pair[0] == pair[1]));
    assert!(!dir.path().join("decoded.wav").exists());
    assert!(source::project_audio(&input, 44100, 0..10, &output, 10, &cancel).is_err());
}
