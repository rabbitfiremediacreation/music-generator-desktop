//! Drum resynthesis: detect hits in a drum stem, let people correct them, and render a sampler layer.
pub(crate) mod commands;
mod detect;
mod envelope;
mod kit;
mod midi;
mod model;
mod render;
mod sample;
mod voice;

use super::{
    jobs,
    layer::{self, Layer, LayerStaging},
    model::RATE,
    wave::{header, sample_value, StereoWave, WaveFormat},
};
use crate::{
    error::{message, Error, Result},
    state::AppState,
};
#[cfg(test)]
pub(crate) use kit::builtin_kits;
pub(crate) use model::{Detection, Hit, Kit, Session};
use serde::Deserialize;
use std::{
    fs::File,
    io::{BufWriter, Write},
};
use tokio_util::sync::CancellationToken;

const SESSION_FILE: &str = "drums.json";
const BLOCK: u64 = 1 << 16;
const MAX_AUDITION_FRAMES: u64 = 20 * RATE as u64;

#[derive(Deserialize)]
pub struct AuditionRequest {
    session: Session,
    first: u64,
    end: u64,
}

/// Transcribe a project track into drum hits.
pub(crate) fn detect(
    state: &AppState,
    id: &str,
    role: &str,
    detection: &Detection,
    cancel: &CancellationToken,
) -> Result<Vec<Hit>> {
    detection.validate()?;
    let (mono, _) = read_mono(state, id, role, cancel)?;
    Ok(detect::detect(&mono, RATE, detection))
}

/// Render the requested excerpt as interleaved before/after stereo float frames.
pub(crate) fn audition(
    state: &AppState,
    id: &str,
    mut request: AuditionRequest,
    cancel: &CancellationToken,
) -> Result<Vec<u8>> {
    let job = jobs::get(state, id)?;
    let frames = job.complete()?.frames;
    let (first, end) = (request.first, request.end);
    if first >= end || end > frames || end - first > MAX_AUDITION_FRAMES {
        return Err(message("stem_drum_range"));
    }
    request.session.validate(frames)?;
    let samples = kit::load(&state.db.root, &request.session.kit)?;
    let drums = render::render(&request.session, &samples, first..end, RATE);
    let mut wave = StereoWave::open_project(
        &layer::audio_path(state, &job, &request.session.source_role)?,
        frames,
    )?;
    let source = read_frames(&mut wave, first, end, cancel)?;
    let layered = request.session.blend == model::Blend::Layer;
    let mut bytes = Vec::with_capacity(source.len() * 16);
    for (before, after) in source.iter().zip(&drums) {
        let mixed = if layered {
            [before[0] + after[0], before[1] + after[1]]
        } else {
            *after
        };
        for value in [before[0], before[1], mixed[0], mixed[1]] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
    Ok(bytes)
}

/// Render the whole session into a new mixer layer and keep the session beside it.
pub(crate) fn apply(
    state: &AppState,
    id: &str,
    mut session: Session,
    cancel: &CancellationToken,
) -> Result<Layer> {
    let job = jobs::get(state, id)?;
    let frames = job.complete()?.frames;
    session.validate(frames)?;
    layer::audio_path(state, &job, &session.source_role)?;
    let samples = kit::load(&state.db.root, &session.kit)?;
    let staging = LayerStaging::new(state, frames)?;
    let mut output = BufWriter::new(File::create(staging.audio())?);
    header(&mut output, WaveFormat::Float32, frames, RATE, 2)?;
    for first in (0..frames).step_by(BLOCK as usize) {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        for frame in render::render(&session, &samples, first..(first + BLOCK).min(frames), RATE) {
            output.write_all(&frame[0].to_le_bytes())?;
            output.write_all(&frame[1].to_le_bytes())?;
        }
    }
    output.flush()?;
    drop(output);
    std::fs::write(
        staging.audio().with_file_name(SESSION_FILE),
        serde_json::to_vec(&session)?,
    )?;
    let name = format!("Drums · {}", session.kit.name);
    staging.publish(state, id, &job.source.id, name, frames, cancel)
}

/// The editable session behind a resynthesized layer, if the layer came from this tool.
pub(crate) fn session(state: &AppState, id: &str, role: &str) -> Result<Option<Session>> {
    if !layer::is_role(role) {
        return Ok(None);
    }
    let audio = layer::path(state, id, role)?;
    let folder = audio
        .parent()
        .ok_or_else(|| message("stem_asset_missing"))?;
    let Ok(path) = super::file(folder, SESSION_FILE) else {
        return Ok(None);
    };
    Ok(Some(serde_json::from_slice(&std::fs::read(path)?)?))
}

fn read_mono(
    state: &AppState,
    id: &str,
    role: &str,
    cancel: &CancellationToken,
) -> Result<(Vec<f32>, u64)> {
    let job = jobs::get(state, id)?;
    let frames = job.complete()?.frames;
    let mut wave = StereoWave::open_project(&layer::audio_path(state, &job, role)?, frames)?;
    let mono = read_frames(&mut wave, 0, frames, cancel)?
        .into_iter()
        .map(|[left, right]| 0.5 * (left + right))
        .collect();
    Ok((mono, frames))
}

fn read_frames(
    wave: &mut StereoWave,
    first: u64,
    end: u64,
    cancel: &CancellationToken,
) -> Result<Vec<[f32; 2]>> {
    wave.seek(first)?;
    let mut frames = Vec::with_capacity((end - first) as usize);
    let mut bytes = vec![0; BLOCK as usize * 8];
    for start in (first..end).step_by(BLOCK as usize) {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let count = (end - start).min(BLOCK) as usize;
        wave.read(&mut bytes[..count * 8])?;
        for frame in bytes[..count * 8].as_chunks::<8>().0 {
            frames.push([sample_value(&frame[..4])?, sample_value(&frame[4..])?]);
        }
    }
    Ok(frames)
}

#[cfg(test)]
mod detect_tests;
#[cfg(test)]
mod qa;
