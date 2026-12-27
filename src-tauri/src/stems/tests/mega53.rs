use super::{engine, export, jobs, mix, model, model_save_dir, source, state, OperationKind};
use crate::{audio_export::AudioFormat, media_folder::MediaFolder};
use std::{io::Cursor, path::PathBuf};
use tokio_util::sync::CancellationToken;

#[tokio::test]
#[ignore = "requires the pinned Mega 53 weights and a prepared PyTorch runtime"]
async fn separates_and_exports_mega53_with_overlapping_outputs() {
    let fixture = PathBuf::from(std::env::var_os("MUSIC_STEM_MEGA53_QA").unwrap());
    let resources = std::env::var_os("MUSIC_STEM_QA_RESOURCES")
        .map(PathBuf::from)
        .unwrap_or_default();
    let backend = std::env::var("MUSIC_STEM_MEGA53_BACKEND").unwrap_or_else(|_| "cpu".into());
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let app = state(root, resources.clone());
    if !engine::installed(&app) {
        engine::test_runtime(root, &fixture.join("runtime")).unwrap();
    }
    let profile = model::get("mvsep-mega-53").unwrap();
    let pin = profile.pin();
    let weights = model_save_dir(root, &profile.artifact);
    let configuration = model_save_dir(root, &profile.configuration);
    let test_resume = std::env::var_os("MUSIC_STEM_MEGA53_RESUME").is_some();
    let partial_bytes = profile.artifact.bytes - 2 * 1024 * 1024;
    if test_resume {
        let mut original = std::fs::File::open(fixture.join(profile.artifact.file)).unwrap();
        let mut partial = std::fs::File::create(weights.with_extension("ckpt.part")).unwrap();
        let copied = std::io::copy(
            &mut std::io::Read::take(&mut original, partial_bytes),
            &mut partial,
        )
        .unwrap();
        assert_eq!(copied, partial_bytes);
    } else {
        std::fs::copy(fixture.join(profile.artifact.file), &weights).unwrap();
        std::fs::copy(fixture.join(profile.configuration.file), &configuration).unwrap();
    }
    let cancel = CancellationToken::new();
    // The first report announces the file, the next one comes from the transfer itself.
    let resumed = std::cell::Cell::new(0);
    model::install(&app, &pin, &cancel, |progress| {
        if progress.phase == "downloading"
            && progress.file == profile.artifact.file
            && progress.downloaded == partial_bytes
            && progress.bytes_per_second == 0
        {
            resumed.set(resumed.get() + 1);
        }
    })
    .await
    .unwrap();
    if test_resume {
        assert!(
            resumed.get() > 1,
            "the transfer must resume at the saved byte offset"
        );
        eprintln!("GitHub release transfer resumed at {partial_bytes} bytes");
    }
    let model = model::catalog(&app)
        .unwrap()
        .models
        .into_iter()
        .find(|entry| entry.profile.id == pin.model)
        .unwrap();
    assert_eq!(model.status, "ready");
    assert_eq!(model.active.unwrap().pin, pin);
    let path = fixture.join("Three-Tone Pulse 21.25s.wav");
    let source = source::snapshot(&app, &path, "Three-Tone Pulse", None, &cancel)
        .await
        .unwrap();
    let request: jobs::Request = serde_json::from_value(serde_json::json!({
        "source_id": source.id, "pin": pin, "name": "Offline Mega 53",
        "start": 0, "end": null, "quality": "standard", "overlap": 0.5,
        "backend": backend, "outputs": ["vocal", "lead-vocal", "back-vocal", "saxophone", "residual"]
    })).unwrap();
    let preview_id = jobs::enqueue(
        &app,
        jobs::Request {
            start: 1.0,
            end: Some(4.0),
            preview: true,
            ..request.clone()
        },
    )
    .unwrap();
    let full_id = jobs::enqueue(&app, request.clone()).unwrap();
    let stopped_id = jobs::enqueue(&app, request).unwrap();
    assert!(model::removal(&app, &pin).unwrap().busy);
    drop(app);

    let app = state(root, resources.clone());
    for id in [&preview_id, &full_id, &stopped_id] {
        let operation = app.runtime.begin(OperationKind::Generation).await.unwrap();
        assert!(
            matches!(app.db.claim_work().unwrap(), Some(jobs::Work::Separate(next)) if next == *id)
        );
        operation.start_song(id);
        jobs::run(&app, id, &operation, || {
            if *id == stopped_id && jobs::get(&app, id).is_ok_and(|job| job.phase == "separating") {
                jobs::cancel(&app, id).unwrap();
            }
        })
        .await;
    }
    assert_eq!(jobs::get(&app, &stopped_id).unwrap().status, "cancelled");
    assert!(!root.join("stems/projects").join(stopped_id).exists());
    let log = std::fs::read_to_string(root.join("logs/stem-separation.log")).unwrap();
    for (id, frames, offset) in [(&preview_id, 132_300, 48_000), (&full_id, 937_125, 0)] {
        let job = jobs::get(&app, id).unwrap();
        assert_eq!(job.status, "done", "{:?}\n{log}", job.error);
        let project = job.complete().unwrap();
        assert_eq!(job.request.pin, pin);
        assert_eq!(
            project.backend,
            if backend == "mps" { "metal" } else { &backend }
        );
        assert_eq!(
            (
                project.rate,
                project.channels,
                project.frames,
                project.source_start_frame
            ),
            (44_100, 2, frames, offset)
        );
        let mix = mix::Mix::defaults(project);
        assert_eq!(
            mix.tracks
                .iter()
                .filter(|track| track.mute)
                .map(|track| track.role.as_str())
                .collect::<Vec<_>>(),
            ["vocal"]
        );
        let original = samples(&job, root, "original");
        let audible: Vec<_> = mix
            .tracks
            .iter()
            .filter(|track| !track.mute)
            .map(|track| samples(&job, root, &track.role))
            .collect();
        assert!(original.iter().enumerate().all(|(index, sample)| {
            (sample - audible.iter().map(|stem| stem[index]).sum::<f32>()).abs() < 1e-6
        }));
        assert!(samples(&job, root, "lead-vocal")
            .iter()
            .any(|value| *value != 0.0));
    }
    eprintln!("{log}");
    model::remove(&app, &pin).unwrap();
    assert!(!weights.exists() && !configuration.exists());
    drop(app);

    let app = state(root, resources);
    let job = jobs::get(&app, &full_id).unwrap();
    let id = export::start(
        &app,
        export::Request {
            project_id: full_id,
            kind: export::Kind::Raw,
            mix: mix::Mix::defaults(job.complete().unwrap()),
            selected: vec!["saxophone".into()],
            format: AudioFormat::Wav,
            wav_format: mix::WaveFormat::Float32,
            sample_rate: None,
            channels: None,
            keep_position: false,
            include_original: false,
            include_mix: false,
        },
    )
    .unwrap();
    assert!(matches!(app.db.claim_work().unwrap(), Some(jobs::Work::Export(next)) if next == id));
    export::run(&app, &id, &cancel, || {}).await;
    let rendered = std::fs::read(export::path(&app, &id, 0).unwrap()).unwrap();
    assert_eq!(
        rendered,
        std::fs::read(
            job.audio_path(&MediaFolder::new(root), "saxophone")
                .unwrap()
        )
        .unwrap()
    );
}

fn samples(job: &jobs::Job, root: &std::path::Path, role: &str) -> Vec<f32> {
    let data = std::fs::read(job.audio_path(&MediaFolder::new(root), role).unwrap()).unwrap();
    let (_, offset) = crate::audio_facts::float_data(&mut Cursor::new(&data)).unwrap();
    let bytes = job.complete().unwrap().frames as usize * 8;
    data[offset as usize..][..bytes]
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(f32::from_le_bytes)
        .collect()
}
