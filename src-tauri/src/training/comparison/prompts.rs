//! What a comparison asks the model for.
use crate::{
    training::dataset::{Clip, Dataset, Recording, Split},
    types::GenerateRequest,
};

const NEUTRAL_SECONDS: f64 = 30.0;
/// Long enough to judge the style, short enough to wait for up to eight pieces.
const SHORTEST: f64 = 10.0;
const LONGEST: f64 = 60.0;

pub(super) struct HeldOut {
    pub recording: String,
    pub request: GenerateRequest,
}

/// The description of a recording that the adapter has never heard, if the dataset has one that
/// this provider may learn from.
pub(super) fn held_out(dataset: &Dataset, provider: &str) -> Option<HeldOut> {
    let mut recordings = dataset.recordings.iter().filter(|recording| {
        recording.split == Split::HeldOut
            && recording.trains_only.is_none_or(|only| only == provider)
    });
    recordings.find_map(|recording| {
        let mut clips = recording.clips.iter();
        let clip = clips.find(|clip| !clip.caption.trim().is_empty())?;
        Some(HeldOut {
            recording: recording.name.clone(),
            request: described(recording, clip, provider),
        })
    })
}

fn described(recording: &Recording, clip: &Clip, provider: &str) -> GenerateRequest {
    let sings = provider == "ace-step" && !clip.lyrics.trim().is_empty();
    GenerateRequest {
        prompt: clip.caption.clone(),
        lyrics: if sings {
            clip.lyrics.clone()
        } else {
            String::new()
        },
        instrumental: !sings,
        duration: (clip.end - clip.start).clamp(SHORTEST, LONGEST),
        bpm: recording.bpm,
        keyscale: recording.key.clone(),
        vocal_language: if sings {
            recording.language.clone()
        } else {
            String::new()
        },
        ..Default::default()
    }
}

/// An instrumental piece from the user's own words.
pub(super) fn neutral(text: &str) -> GenerateRequest {
    GenerateRequest {
        prompt: text.into(),
        duration: NEUTRAL_SECONDS,
        ..Default::default()
    }
}
