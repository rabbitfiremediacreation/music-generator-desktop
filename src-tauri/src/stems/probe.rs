use super::{engine, jobs, mix, model, wave};
use crate::{
    db::Database,
    error::{message, Result},
    runtime::OperationKind,
    state::AppState,
    types::Settings,
};
use serde_json::{json, Value};
use std::{
    fs::File,
    io::BufWriter,
    path::{Path, PathBuf},
};

const SECONDS: u32 = 2;
const OUTPUTS: [&str; 4] = ["vocal", "lead-vocal", "saxophone", "residual"];

/// Verify the distributed executable with its normal engine installer and separation worker.
pub fn cli() -> Option<i32> {
    if std::env::args_os().nth(1)?.to_str()? != "--stem-separation-probe" {
        return None;
    }
    let result = tokio::runtime::Runtime::new()
        .map_err(Into::into)
        .and_then(|runtime| runtime.block_on(verify()));
    match result {
        Ok(report) => {
            println!("{report}");
            Some(0)
        }
        Err(error) => {
            eprintln!("Mega 53 package probe: {error}");
            Some(1)
        }
    }
}

async fn verify() -> Result<Value> {
    let directory = tempfile::Builder::new().prefix("mega53-probe-").tempdir()?;
    let result = verify_in(directory.path()).await;
    if result.is_err() {
        if let Ok(log) = std::fs::read_to_string(directory.path().join("logs/stem-separation.log"))
        {
            let lines: Vec<_> = log.lines().collect();
            eprintln!("{}", lines[lines.len().saturating_sub(30)..].join("\n"));
        }
    }
    result
}

async fn verify_in(root: &Path) -> Result<Value> {
    let input = root.join("Probe.wav");
    write_source(&input)?;
    let executable = std::env::current_exe()?;
    let resources = executable
        .parent()
        .and_then(Path::parent)
        .map(|bundle| bundle.join("Resources"))
        .unwrap_or_default();
    let state = AppState::new(Database::open(root)?, resources);
    let settings = Settings {
        setup_complete: true,
        models_dir: root.join("models").to_string_lossy().into(),
        songs_dir: root.join("songs").to_string_lossy().into(),
        ..Settings::default()
    };
    state.db.save_settings(&settings)?;
    state.restore_setup()?;
    let cancel = state.runtime.cancellation();
    eprintln!("Mega 53 package probe: preparing stem runtime");
    engine::install(&state, &cancel, |_| {}).await?;
    let profile = model::get("mvsep-mega-53")?;
    if let Some(fixture) = std::env::var_os("MUSIC_STEM_MEGA53_QA").map(PathBuf::from) {
        for artifact in [profile.artifact, profile.configuration].map(|asset| asset.pinned()) {
            let models = Path::new(&settings.models_dir);
            std::fs::create_dir_all(artifact.folder(models))?;
            std::fs::copy(fixture.join(&artifact.file), artifact.path(models))?;
        }
    }
    eprintln!("Mega 53 package probe: installing and loading the model");
    model::install(&state, &profile.pin(), &cancel, |_| {}).await?;

    for (start, end, preview) in [(0.5, 1.5, true), (0.0, f64::from(SECONDS), false)] {
        eprintln!("Mega 53 package probe: separating {start}–{end}s (preview: {preview})");
        let options: jobs::Options = serde_json::from_value(json!({
            "model_id": profile.id, "start": start, "end": end, "backend": "cpu",
            "preview": preview, "outputs": OUTPUTS,
        }))?;
        let request = options.request(&state, jobs::Input::File(&input)).await?;
        let id = jobs::enqueue(&state, request)?;
        let operation = state.runtime.begin(OperationKind::Generation).await?;
        if !matches!(state.db.claim_work()?, Some(jobs::Work::Separate(next)) if next == id) {
            return Err(message("Unexpected work in the isolated probe"));
        }
        operation.start_song(&id);
        jobs::run(&state, &id, &operation, || {}).await;
        let job = jobs::get(&state, &id)?;
        let project = job.complete().map_err(|_| {
            message(
                job.error
                    .clone()
                    .unwrap_or_else(|| "Mega 53 probe did not complete".into()),
            )
        })?;
        let frames = ((end - start) * f64::from(model::RATE)).round() as u64;
        if project.backend != "cpu"
            || project.rate != model::RATE
            || project.frames != frames
            || project.roles != OUTPUTS
            || project.source_start_frame != (start * f64::from(model::RATE)).round() as u64
        {
            return Err(message("Mega 53 probe returned unexpected output metadata"));
        }
        for role in OUTPUTS {
            let path = job.audio_path(&state.db.media()?, role)?;
            if mix::verify_wave(&path, frames, &cancel)? <= 0.0 {
                return Err(message(format!(
                    "Mega 53 probe produced a silent {role} stem"
                )));
            }
        }
    }
    Ok(
        json!({ "model": profile.id, "revision": profile.revision, "backend": "cpu", "outputs": OUTPUTS }),
    )
}

fn write_source(path: &Path) -> Result<()> {
    let frames = u64::from(model::RATE * SECONDS);
    let mut file = BufWriter::new(File::create(path)?);
    wave::header(&mut file, wave::WaveFormat::Float32, frames, model::RATE, 2)?;
    for frame in 0..frames {
        let time = frame as f32 / model::RATE as f32;
        let phase = std::f32::consts::TAU * time;
        let tone = (phase * 440.0).sin() * 0.2;
        wave::WaveFormat::Float32.write_sample(&mut file, tone)?;
        wave::WaveFormat::Float32.write_sample(&mut file, tone + (phase * 267.0).sin() * 0.15)?;
    }
    std::io::Write::flush(&mut file)?;
    Ok(())
}
