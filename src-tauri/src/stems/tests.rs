#[cfg(unix)]
use super::{engine, export, layer, mix, source};
use super::{jobs, model};
#[cfg(unix)]
use crate::{audio_export::AudioFormat, media_folder::MediaFolder, runtime::OperationKind};
use crate::{db::Database, state::AppState};
use std::path::{Path, PathBuf};
#[cfg(unix)]
use tokio_util::sync::CancellationToken;

mod export_names;
mod import;
#[cfg(unix)]
mod mcp_client;
#[cfg(unix)]
mod mega53;
pub(super) mod project_management;
#[cfg(any(
    all(target_os = "macos", target_arch = "aarch64"),
    all(target_os = "linux", target_arch = "x86_64")
))]
mod saved_jobs;

pub(super) fn state(root: &Path, resources: PathBuf) -> AppState {
    let db = Database::open(root).unwrap();
    let settings = crate::types::Settings {
        setup_complete: true,
        models_dir: root.join("models").to_string_lossy().into(),
        songs_dir: root.join("songs").to_string_lossy().into(),
        ..Default::default()
    };
    db.save_settings(&settings).unwrap();
    let state = AppState::new(db, resources);
    state.restore_setup().unwrap();
    state
}

#[cfg(unix)]
fn synthetic_audio(path: &Path) {
    let rate = 48_000_u32;
    let frames = 4 * rate;
    let size = frames * 2;
    let mut wave = Vec::with_capacity(size as usize + 44);
    wave.extend_from_slice(b"RIFF");
    wave.extend_from_slice(&(size + 36).to_le_bytes());
    wave.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wave.extend_from_slice(&rate.to_le_bytes());
    wave.extend_from_slice(&(rate * 2).to_le_bytes());
    wave.extend_from_slice(b"\x02\0\x10\0data");
    wave.extend_from_slice(&size.to_le_bytes());
    for frame in 0..frames {
        let radians = std::f32::consts::TAU * 440.0 * frame as f32 / rate as f32;
        wave.extend_from_slice(&((radians.sin() * 4096.0).round() as i16).to_le_bytes());
    }
    std::fs::write(path, wave).unwrap();
}

#[cfg(unix)]
fn model_save_dir(root: &Path, artifact: &model::Artifact) -> PathBuf {
    let models = root.join("models");
    let artifact = artifact.pinned();
    std::fs::create_dir_all(artifact.folder(&models)).unwrap();
    artifact.path(&models)
}

#[cfg(unix)]
fn verify_reconstruction(root: &Path, job: &jobs::Job, profile: &model::Profile) {
    let project = job.complete().unwrap();
    let samples = |role| {
        let bytes = std::fs::read(job.audio_path(&MediaFolder::new(root), role).unwrap()).unwrap();
        let (_, offset) =
            crate::audio_facts::float_data(&mut std::io::Cursor::new(&bytes)).unwrap();
        bytes[offset as usize..][..project.frames as usize * 8]
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(f32::from_le_bytes)
            .collect::<Vec<_>>()
    };
    let native: Vec<_> = profile.roles.iter().map(|role| samples(role)).collect();
    let original = samples("original");
    let residual = samples("residual");
    let backing = samples("instrumental");
    let no_drums = samples("no_drums");
    let lead = |role| &native[profile.roles.iter().position(|name| *name == role).unwrap()];
    let vocals = lead("vocals");
    let drums = lead("drums");
    for i in 0..original.len() {
        let sum: f32 = native.iter().map(|stem| stem[i]).sum();
        assert!((sum + residual[i] - original[i]).abs() < 1e-6);
        assert!((sum - vocals[i] - backing[i]).abs() < 1e-6);
        assert!((sum - drums[i] - no_drums[i]).abs() < 1e-6);
    }
    eprintln!(
        "Peak reconstruction difference: {:.6}",
        residual.iter().copied().map(f32::abs).fold(0.0, f32::max)
    );
}

#[tokio::test]
#[cfg(unix)]
#[ignore = "requires pinned weights and a prepared audio.cpp or PyTorch runtime"]
async fn offline_separation_mix_and_export_after_restart_and_model_removal() {
    let fixture = PathBuf::from(
        std::env::var_os("MUSIC_STEM_QA").expect("point MUSIC_STEM_QA to fixture files"),
    );
    let runtimes = std::env::var_os("MUSIC_STEM_QA_RESOURCES")
        .map(PathBuf::from)
        .unwrap_or_default();
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let source_file = root.join("reference.wav");
    synthetic_audio(&source_file);
    let bytes = std::fs::read(&source_file).unwrap();
    let cancel = CancellationToken::new();
    let profile =
        model::get(&std::env::var("MUSIC_STEM_QA_MODEL").unwrap_or_else(|_| "htdemucs".into()))
            .unwrap();
    let pin = profile.pin();
    let first = state(root, runtimes.clone());
    if !engine::installed(&first) && !profile.native_available(&first) {
        engine::test_runtime(root, &fixture.join("runtime")).unwrap();
    }
    let model_path = model_save_dir(root, &profile.artifact);
    let config_path = model_save_dir(root, &profile.configuration);
    let online = std::env::var_os("MUSIC_STEM_QA_DOWNLOAD").is_some();
    if online {
        use std::io::Read;
        let stable = std::fs::File::open(fixture.join(profile.artifact.file)).unwrap();
        let partial = model_path.with_extension("safetensors.part");
        std::io::copy(
            &mut stable.take(2 * 1024 * 1024),
            &mut std::fs::File::create(partial).unwrap(),
        )
        .unwrap();
    } else {
        std::fs::copy(fixture.join(profile.configuration.file), &config_path).unwrap();
        std::fs::copy(fixture.join(profile.artifact.file), &model_path).unwrap();
    }
    let native = std::env::var("MUSIC_STEM_QA_NATIVE").ok();
    let job_id =
        mcp_client::install_and_separate(first, &source_file, profile, native.is_some()).await;
    if online {
        eprintln!("Pinned Hugging Face configuration and checkpoint download verified.");
    }

    // Reopen with a durable queued job and run the identical worker path used in the GUI.
    let second = state(root, runtimes.clone());
    assert!(model::catalog(&second)
        .unwrap()
        .models
        .iter()
        .any(|model| model.status == "ready"));
    assert_eq!(
        jobs::list(&second, None, None, Some("none"), 0).unwrap()[0].id,
        job_id
    );
    assert!(model::remove(&second, &pin).is_err());
    let operation = second
        .runtime
        .begin(OperationKind::Generation)
        .await
        .unwrap();
    assert!(
        matches!(second.db.claim_work().unwrap(), Some(jobs::Work::Separate(id)) if id == job_id)
    );
    operation.start_song(&job_id);
    let mut rollback = pin.clone();
    rollback.revision = "99".repeat(20);
    second.db.lock().execute(
        "INSERT INTO stem_models(model,repository,revision,active,installed_at,artifact)
         SELECT model,repository,?4,0,installed_at,artifact FROM stem_models WHERE model=?1 AND repository=?2 AND revision=?3",
        rusqlite::params![pin.model, pin.repository, pin.revision, rollback.revision],
    ).unwrap();
    model::activate(&second, &rollback).unwrap();
    assert_eq!(
        model::catalog(&second)
            .unwrap()
            .models
            .iter()
            .find(|item| item.profile.id == profile.id)
            .unwrap()
            .active
            .as_ref()
            .unwrap()
            .pin,
        rollback
    );
    jobs::run(&second, &job_id, &operation, || {}).await;
    drop(operation);
    let job = jobs::get(&second, &job_id).unwrap();
    assert_eq!(
        job.status,
        "done",
        "{:?} {}",
        job.error,
        std::fs::read_to_string(root.join("logs/stem-separation.log")).unwrap_or_default()
    );
    let source = &job.source;
    let project = job.complete().unwrap();
    match native.as_deref() {
        Some("fallback") => {
            assert_eq!(project.engine, model::ENGINE);
            assert_eq!(project.backend, "cpu");
            let log = std::fs::read_to_string(root.join("logs/stem-separation.log")).unwrap();
            assert!(log.contains("audio.cpp separation failed, switching to PyTorch"));
            assert!(log.contains("audio.cpp -> PyTorch separation complete: backend=cpu"));
        }
        Some(_) => {
            assert_eq!(project.engine, "audio.cpp");
            assert_eq!(project.backend, super::native::BACKEND);
            if cfg!(target_os = "linux") {
                let log = std::fs::read_to_string(root.join("logs/stem-separation.log")).unwrap();
                assert!(log.contains("backend=cpu"));
                assert!(!log.contains("metal"));
            }
        }
        None => {}
    }
    assert_eq!(
        (
            project.rate,
            project.channels,
            project.frames,
            project.source_start_frame
        ),
        (44_100, 2, 132_414, 7_200)
    );
    assert_eq!(job.request.pin, pin);
    verify_reconstruction(root, &job, profile);
    let original_stem = job.audio_path(&MediaFolder::new(root), "vocals").unwrap();
    let raw = std::fs::read(&original_stem).unwrap();
    for role in &project.roles {
        mix::verify_wave(
            &job.audio_path(&MediaFolder::new(root), role).unwrap(),
            project.frames,
            &cancel,
        )
        .unwrap();
    }
    assert!(
        mix::verify_wave(
            &job.audio_path(&MediaFolder::new(root), "original").unwrap(),
            project.frames,
            &cancel,
        )
        .unwrap()
            > 0.1
    );
    assert_eq!(std::fs::read(&source_file).unwrap(), bytes);
    let stopped_id = jobs::enqueue(
        &second,
        jobs::Request {
            name: "Cancelled separation".into(),
            preview: true,
            ..job.request.clone()
        },
    )
    .unwrap();
    let operation = second
        .runtime
        .begin(OperationKind::Generation)
        .await
        .unwrap();
    assert!(
        matches!(second.db.claim_work().unwrap(), Some(jobs::Work::Separate(candidate)) if candidate == stopped_id)
    );
    operation.start_song(&stopped_id);
    jobs::run(&second, &stopped_id, &operation, || {
        if jobs::get(&second, &stopped_id).is_ok_and(|job| job.phase == "separating") {
            jobs::cancel(&second, &stopped_id).unwrap();
        }
    })
    .await;
    let stopped = jobs::get(&second, &stopped_id).unwrap();
    assert_eq!(stopped.status, "cancelled");
    assert!(stopped.project.is_none());
    drop(operation);

    let original = job.audio_path(&MediaFolder::new(root), "original").unwrap();
    let imported = layer::import(&second, &job_id, &original, "Additional layer")
        .await
        .unwrap();
    assert!(layer::path(&second, &job_id, &imported.role)
        .unwrap()
        .is_file());
    let original_path = source.original(&MediaFolder::new(root)).unwrap();
    std::fs::remove_file(&original_path).unwrap();
    assert!(source.original(&MediaFolder::new(root)).is_err());
    assert!(source::relink(&second, &source.id, &original)
        .await
        .is_err());
    source::relink(&second, &source.id, &source_file)
        .await
        .unwrap();
    assert_eq!(std::fs::read(original_path).unwrap(), bytes);
    assert_eq!(model::removal(&second, &pin).unwrap().bytes, 0);
    model::remove(&second, &pin).unwrap();
    assert!(model_path.is_file() && config_path.is_file());
    model::remove(&second, &rollback).unwrap();
    assert!(!model_path.exists());
    assert!(!config_path.exists());

    let mut mix = mix::Mix::defaults(project);
    for track in &mut mix.tracks {
        track.mute = track.role == "vocals";
        track.solo = matches!(track.role.as_str(), "bass" | "drums");
        if track.role == "bass" {
            track.gain_db = -6.0;
        }
    }
    let mut extra = mix::Track::new(&imported.role);
    extra.name = imported.name;
    mix.tracks.push(extra);
    let version = mix::save(&second, &job_id, None, "Two instruments", mix.clone()).unwrap();
    let request = export::Request {
        project_id: job_id.clone(),
        kind: export::Kind::Raw,
        mix: mix.clone(),
        selected: vec!["vocals".into()],
        format: AudioFormat::Wav,
        wav_format: mix::WaveFormat::Float32,
        sample_rate: None,
        channels: None,
        keep_position: false,
        include_original: false,
        include_mix: false,
    };
    let raw_id = export::start(&second, request.clone()).unwrap();
    let region = mix::Mix {
        first: 100,
        end: 1100,
        looping: true,
        ..mix
    };
    let mix_id = export::start(
        &second,
        export::Request {
            kind: export::Kind::Mix,
            mix: region.clone(),
            keep_position: true,
            ..request.clone()
        },
    )
    .unwrap();
    let package_id = export::start(
        &second,
        export::Request {
            kind: export::Kind::Package,
            mix: region.clone(),
            keep_position: true,
            include_mix: true,
            include_original: true,
            ..request.clone()
        },
    )
    .unwrap();
    let pcm_id = export::start(
        &second,
        export::Request {
            kind: export::Kind::Processed,
            wav_format: mix::WaveFormat::Pcm24,
            sample_rate: Some(48_000),
            channels: Some(1),
            mix: region.clone(),
            ..request.clone()
        },
    )
    .unwrap();
    let mp3_id = if std::env::var_os("MUSIC_STEM_QA_SUPERVISOR").is_some()
        && crate::audio_export::available(&second.resources).contains(&AudioFormat::Mp3)
    {
        Some(
            export::start(
                &second,
                export::Request {
                    kind: export::Kind::Mix,
                    format: AudioFormat::Mp3,
                    ..request.clone()
                },
            )
            .unwrap(),
        )
    } else {
        None
    };
    let mut edited = region.clone();
    edited.master_db = -60.0;
    for track in &mut edited.tracks {
        track.mute = true;
    }
    mix::save(
        &second,
        &job_id,
        Some(&version.id),
        "Updated after export was queued",
        edited,
    )
    .unwrap();
    let cancelled = export::start(&second, request).unwrap();
    assert!(export::cancel(&second, &cancelled).unwrap());
    drop(second);

    let third = state(root, runtimes);
    assert_eq!(mix::versions(&third, &job_id).unwrap()[0].id, version.id);
    for id in [&raw_id, &mix_id, &package_id, &pcm_id]
        .into_iter()
        .chain(mp3_id.iter())
    {
        let operation = third
            .runtime
            .begin(OperationKind::Generation)
            .await
            .unwrap();
        assert!(
            matches!(third.db.claim_work().unwrap(), Some(jobs::Work::Export(candidate)) if candidate == *id)
        );
        operation.start_song(id);
        jobs::run_export(&third, id, &operation, || {}).await;
        assert_eq!(export::get(&third, id).unwrap().status, "done");
    }
    assert_eq!(
        std::fs::read(export::path(&third, &raw_id, 0).unwrap()).unwrap(),
        raw
    );
    assert_eq!(std::fs::read(original_stem).unwrap(), raw);
    let mixed = export::path(&third, &mix_id, 0).unwrap();
    let mut file = std::fs::File::open(&mixed).unwrap();
    let (facts, start) = crate::audio_facts::float_data(&mut file).unwrap();
    assert_eq!(facts.frames, region.end);
    let rendered = std::fs::read(mixed).unwrap();
    assert!(rendered[start as usize..start as usize + 800]
        .iter()
        .all(|byte| *byte == 0));
    let audible: Vec<_> = region
        .audible()
        .map(|track| {
            let path = job
                .audio_path(&MediaFolder::new(root), &track.role)
                .unwrap();
            let bytes = std::fs::read(&path).unwrap();
            let (_, offset) =
                crate::audio_facts::float_data(&mut std::io::Cursor::new(&bytes)).unwrap();
            (bytes, offset as usize, mix::amplitude(track.gain_db))
        })
        .collect();
    for frame in region.first as usize..region.end as usize {
        let expected: f32 = audible
            .iter()
            .map(|(samples, start, gain)| {
                let index = start + frame * 8;
                f32::from_le_bytes(samples[index..index + 4].try_into().unwrap()) * gain
            })
            .sum();
        let offset = start as usize + frame * 8;
        let actual = f32::from_le_bytes(rendered[offset..offset + 4].try_into().unwrap());
        assert!((expected - actual).abs() <= 1e-6);
    }
    let mut packet = zip::ZipArchive::new(
        std::fs::File::open(export::path(&third, &package_id, 0).unwrap()).unwrap(),
    )
    .unwrap();
    let manifest: serde_json::Value =
        serde_json::from_reader(packet.by_name("manifest.json").unwrap()).unwrap();
    assert_eq!(manifest["separation"]["pin"]["revision"], pin.revision);
    assert_eq!(manifest["first_frame"], region.first);
    assert_eq!(manifest["mix"]["version"], 2);
    assert_eq!(manifest["files"].as_array().unwrap().len(), 2);
    assert!(packet.by_name("original-source.wav").is_ok());
    if let Some(mp3_id) = mp3_id {
        eprintln!("MP3 conversion through the existing codec service verified.");
        let mp3 = std::fs::read(export::path(&third, &mp3_id, 0).unwrap()).unwrap();
        assert!(mp3.starts_with(b"ID3") || (mp3[0] == 0xff && mp3[1] & 0xe0 == 0xe0));
    }
    let pcm = std::fs::read(export::path(&third, &pcm_id, 0).unwrap()).unwrap();
    let facts = crate::audio_facts::wav_facts(&pcm).unwrap();
    assert_eq!(
        (
            facts.sample_rate_hz,
            facts.channels,
            facts.bits_per_sample,
            facts.frames
        ),
        (48_000, 1, 24, 1088)
    );
    assert_eq!(export::get(&third, &cancelled).unwrap().status, "cancelled");
    assert!(export::path(&third, &cancelled, 0).is_err());
    eprintln!("Offline separation ({}) with {} at 44.1 kHz, {} synchronized stems; raw, mixed and ZIP exports verified after model removal and restart.", project.backend, profile.name, project.roles.len());
}

#[test]
fn reopens_interrupted_work_and_only_cleans_managed_staging() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let first = state(root, PathBuf::new());
    let directory = root.join("stems/projects");
    let staging = directory.join(".project-test");
    let unknown = directory.join("notes");
    std::fs::create_dir_all(&staging).unwrap();
    std::fs::create_dir_all(&unknown).unwrap();
    first.db.lock().execute_batch(
        "INSERT INTO stem_sources(id,data) VALUES('source','{}');
         INSERT INTO stem_jobs(id,source_id,request,status,phase,created_at) VALUES('job','source','{}','running','separating','2026');",
    ).unwrap();
    drop(first);
    let second = state(root, PathBuf::new());
    super::discard_leftovers(&second.db).unwrap();
    let result: (String, String) = second
        .db
        .lock()
        .query_row(
            "SELECT status,error FROM stem_jobs WHERE id='job'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(result, ("error".into(), "stem_interrupted".into()));
    assert!(unknown.is_dir());
    assert!(!staging.exists());
}

pub(super) fn native_fixture(root: &Path) -> AppState {
    let resources = root.join("resources");
    let provider = resources.join("engine/providers/audio.cpp");
    std::fs::create_dir_all(provider.join("model_specs")).unwrap();
    std::fs::write(
        provider
            .join("audiocpp_cli")
            .with_extension(std::env::consts::EXE_EXTENSION),
        [],
    )
    .unwrap();
    let app = state(root, resources);
    assert!(!model::catalog(&app).unwrap().engine_ready);
    for family in ["htdemucs", "htdemucs_6stems"] {
        std::fs::write(provider.join(format!("model_specs/{family}.json")), "{}").unwrap();
    }
    app
}

/// Record the pinned revision of `profile` as the installed and active one.
#[cfg(any(
    all(target_os = "macos", target_arch = "aarch64"),
    all(target_os = "linux", target_arch = "x86_64")
))]
fn activate_pinned(app: &AppState, profile: &model::Profile) {
    let pin = profile.pin();
    app.db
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
}

#[test]
fn native_catalog_enables_only_demucs_and_keeps_the_saved_preference() {
    use crate::types::StemEngine;
    let dir = tempfile::tempdir().unwrap();
    let app = native_fixture(dir.path());
    let catalog = model::catalog(&app).unwrap();
    if !super::engine::supported() {
        assert!(!catalog.native_available);
        return;
    }
    assert_eq!(
        super::native::BACKEND,
        if cfg!(target_os = "macos") {
            "metal"
        } else {
            "cpu"
        }
    );
    assert!(catalog.engine_ready && catalog.native_available && !catalog.pytorch_available);
    assert_eq!(catalog.preferred_engine, StemEngine::AudioCpp);
    assert_eq!(app.db.settings().unwrap().stem_engine, StemEngine::Pytorch);
    for model in catalog.models {
        let expected = if model.profile.is_mega53() {
            "engine_missing_status"
        } else {
            "available"
        };
        assert_eq!(model.status, expected);
    }
    assert_eq!(
        jobs::tracks::ensure_available(&app)
            .unwrap_err()
            .to_string(),
        "stem_model_missing"
    );
}

#[cfg(any(
    all(target_os = "macos", target_arch = "aarch64"),
    all(target_os = "linux", target_arch = "x86_64")
))]
#[tokio::test]
async fn incompatible_native_update_keeps_the_active_revision() {
    use rusqlite::params;
    use sha2::{Digest, Sha256};
    let root = tempfile::tempdir().unwrap();
    let app = native_fixture(root.path());
    let profile = model::get("htdemucs").unwrap();
    let mut pin = profile.pin();
    activate_pinned(&app, profile);
    let cancel = CancellationToken::new();
    pin.revision = "invalid".into();
    assert_eq!(
        model::install(&app, &pin, &cancel, |_| {})
            .await
            .unwrap_err()
            .to_string(),
        "stem_hf_repository"
    );

    // A resumed Hub candidate has a correct hash and size but a truncated header.
    pin.revision = "ac".repeat(20);
    let data = 128u64.to_le_bytes();
    let mut artifact = profile.artifact.pinned();
    artifact.bytes = data.len() as u64;
    artifact.sha256 = format!("{:x}", Sha256::digest(data));
    let models = root.path().join("models");
    std::fs::create_dir_all(artifact.folder(&models)).unwrap();
    std::fs::write(artifact.path(&models), data).unwrap();
    std::fs::write(
        model_save_dir(root.path(), &profile.configuration),
        "models: ['955717e8']\n",
    )
    .unwrap();
    app.db
        .lock()
        .execute(
            "INSERT INTO stem_model_transfers(model,repository,revision,artifact)
        VALUES(?1,?2,?3,?4)",
            params![
                pin.model,
                pin.repository,
                pin.revision,
                serde_json::to_string(&artifact).unwrap()
            ],
        )
        .unwrap();
    assert_eq!(
        model::install(&app, &pin, &cancel, |_| {})
            .await
            .unwrap_err()
            .to_string(),
        "stem_model_incompatible"
    );
    let current = model::catalog(&app).unwrap().models.remove(0);
    assert_eq!(current.active.unwrap().pin, profile.pin());
    assert_eq!(current.installed.len(), 1);
    assert_eq!(current.pending.unwrap().pin, pin);
}
