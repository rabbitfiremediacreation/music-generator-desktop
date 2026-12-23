//! How far a song is, read from the messages of the engine.
use crate::engine::progress::Progress;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, str::FromStr};

/// Music codes and sound frames per second of music.
const CODES_PER_SECOND: u32 = 25;
/// Frames of the first piece of sound, and new frames in every further one.
const FIRST_WINDOW: u32 = 768;
const NEXT_WINDOW: u32 = 512;

/// What the engine told so far. Tests of the engine define the wording of its messages.
#[derive(Debug, Default)]
pub(super) struct Stages {
    /// Codes that fill the requested length. The model may stop earlier.
    expected_codes: u32,
    planning: bool,
    written: Option<u32>,
    /// Known once the last code is written.
    codes: Option<u32>,
    windows: u32,
    all_windows: bool,
    measurements: Measurements,
}

/// Facts for the test report.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub(super) struct Measurements {
    /// The backend each model runs on, such as `Vulkan0`.
    backends: BTreeMap<String, String>,
    music_codes: Option<u32>,
    music_code_seconds: Option<f64>,
    dit_seconds: f64,
    decoder_seconds: f64,
    total_seconds: Option<f64>,
}

impl Stages {
    pub fn new(seconds: u32) -> Self {
        Self {
            expected_codes: seconds * CODES_PER_SECOND,
            ..Default::default()
        }
    }

    pub fn measurements(&self) -> &Measurements {
        &self.measurements
    }

    /// Take in one message. Others than the known ones say nothing about the progress.
    pub fn read(&mut self, message: &str) {
        let facts = &mut self.measurements;
        if let Some(plan) = message.strip_prefix("[LM] Plan") {
            self.planning |= !plan.is_empty();
        } else if let Some(step) = message.strip_prefix("[LM] Music step ") {
            self.written = step.parse().ok();
        } else if message.starts_with("[LM] Music prefill") {
            self.written = Some(0);
        } else if let Some(music) = message.strip_prefix("[LM] Music: ") {
            self.codes = number_before(music, " tokens");
            facts.music_codes = self.codes;
            facts.music_code_seconds = number_before(music, " s (");
        } else if let Some(window) = message.strip_prefix("[Render] Window: ") {
            self.windows += 1;
            self.all_windows |= window.contains(", last,");
            facts.dit_seconds += milliseconds(window);
        } else if let Some(audio) = message.strip_prefix("[Render] Audio: ") {
            facts.decoder_seconds += milliseconds(audio);
        } else if let Some(generated) = message.strip_prefix("[Pipeline] Generated: ") {
            facts.total_seconds = number_before(generated, " s");
        } else if let Some((model, backend)) = message
            .strip_prefix("[Load] ")
            .and_then(|load| load.split_once(" backend: "))
        {
            let backend = backend.split_whitespace().next().unwrap_or_default();
            facts.backends.insert(model.into(), backend.into());
        }
    }

    /// Sound is rendered beside the writing unless the engine saves memory.
    /// It counts once all codes are written, so the progress never runs backwards.
    pub fn progress(&self, elapsed_seconds: u64) -> Progress {
        let (phase, steps) = match (self.codes, self.written) {
            (Some(_), _) if self.all_windows => ("vae", None),
            (Some(codes), _) => ("dit", Some((self.windows, windows(codes)))),
            (None, Some(written)) => ("lm", Some((written, self.expected_codes))),
            (None, None) if self.planning => ("planning", None),
            (None, None) => ("loading", None),
        };
        Progress {
            step: steps.map(|(step, total)| step.min(total)),
            total_steps: steps.map(|(_, total)| total),
            elapsed_seconds,
            ..Progress::new(phase)
        }
    }
}

/// Number of pieces in which the engine renders a song.
fn windows(codes: u32) -> u32 {
    1 + codes.saturating_sub(FIRST_WINDOW).div_ceil(NEXT_WINDOW)
}

/// The number right before a unit, such as `12.3` in `750 steps, 12.3 s (16.4 ms/step)`.
fn number_before<T: FromStr>(text: &str, unit: &str) -> Option<T> {
    let (before, _) = text.split_once(unit)?;
    before.rsplit(' ').next()?.parse().ok()
}

fn milliseconds(text: &str) -> f64 {
    number_before::<f64>(text, " ms").unwrap_or_default() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(progress: Progress) -> (&'static str, Option<u32>, Option<u32>) {
        (progress.phase, progress.step, progress.total_steps)
    }

    #[test]
    fn the_messages_of_a_song_become_its_progress() {
        let mut stages = Stages::new(60);
        for (message, expected) in [
            ("[Store] Created (policy=NEVER)", ("loading", None, None)),
            (
                "[LM] Plan prefill: 90 ms, top_k=50, songs=1",
                ("planning", None, None),
            ),
            ("[LM] Plan step 100", ("planning", None, None)),
            (
                "[LM] Music prefill: 90 ms, top_k=50, songs=1",
                ("lm", Some(0), Some(1500)),
            ),
            ("[LM] Music step 100", ("lm", Some(100), Some(1500))),
            (
                "[Render] Window: frames 0 to 768, 990 ms",
                ("lm", Some(100), Some(1500)),
            ),
            (
                "[LM] Music: 1400 tokens over 1 songs, 1400 steps, 23.8 s (17.0 ms/step)",
                ("dit", Some(1), Some(3)),
            ),
            (
                "[Render] Audio: frames 0 to 768, 462 ms",
                ("dit", Some(1), Some(3)),
            ),
            (
                "[Render] Window: frames 512 to 1280, 985 ms",
                ("dit", Some(2), Some(3)),
            ),
            (
                "[Render] Window: frames 1024 to 1400, last, 866 ms",
                ("vae", None, None),
            ),
            (
                "[Pipeline] Generated: 1 tracks, 31.5 s",
                ("vae", None, None),
            ),
        ] {
            stages.read(message);
            assert_eq!(steps(stages.progress(3)), expected, "{message}");
            assert_eq!(stages.progress(3).elapsed_seconds, 3);
        }
        let facts = stages.measurements();
        assert_eq!(facts.music_codes, Some(1400));
        assert_eq!(facts.music_code_seconds, Some(23.8));
        assert!((facts.dit_seconds - 2.841).abs() < 1e-9);
        assert!((facts.decoder_seconds - 0.462).abs() < 1e-9);
        assert_eq!(facts.total_seconds, Some(31.5));
    }

    #[test]
    fn the_report_names_the_backend_of_every_model() {
        let mut stages = Stages::new(5);
        stages.read("[Load] LM backend: Vulkan0 (CPU threads: 8)");
        stages.read("[Load] AudioDecoder backend: Vulkan0 (shared)");
        let backends = &stages.measurements().backends;
        assert_eq!(backends["LM"], "Vulkan0");
        assert_eq!(backends["AudioDecoder"], "Vulkan0");
    }

    #[test]
    fn a_short_song_is_one_piece() {
        assert_eq!(
            [125, 768, 769, 1280, 1281, 15_000].map(windows),
            [1, 1, 2, 2, 3, 29]
        );
    }
}
