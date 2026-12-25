//! From a recording to the music tokens the language model would write for it.
//!
//! ACE Music has not published its tokenizer. This is the way of `flash_tokenize.py` by
//! HoppouAI, revision `4bf3f89aedf20ee4bda487e56814e7dfa730dc02` of
//! `HoppouAI/ACE-Music-v1-Flash-LM-Audio-Tokenizer`: Flash's own language model reads the
//! latents of a recording twice and, changed by a LoRA, names the token of each row.

mod encoder;
mod limiter;
mod phrase;
mod projector;
#[cfg(test)]
mod proof;
mod pyramid;
mod spectrum;
mod wav;

use crate::{
    model::{
        language::{Head, LanguageModel, Sequence},
        lora::Source,
    },
    plan,
    tokens::Text,
};
use anyhow::{Context, Result};
use encoder::Encoder;
use mlx_rs::{ops, ops::indexing::IndexOp, transforms::eval, Array, Dtype};
use projector::Projector;
use std::{ops::Range, path::Path};
pub use wav::{read, Stereo};

const ENCODER: &str = "ace_spec_encoder_v2.safetensors";
const PROJECTOR: &str = "flash-audiotok-lm-projector.safetensors";
const ADAPTER: &str = "flash-audiotok-lm-lora.safetensors";
/// Files the folder of the tokenizer must have.
pub const FILES: [&str; 3] = [ENCODER, PROJECTOR, ADAPTER];
/// Rows heard at once, 200 seconds, and how far behind it the next window starts.
const WINDOW: usize = 5000;
const STRIDE: usize = 4000;
/// Longest part of a prompt computed at once.
const PREFILL: i32 = 2048;

/// One window of a recording and the rows of it that count: where two windows overlap, each
/// gives the half that is further from its edge.
#[derive(Debug, PartialEq)]
struct Window {
    heard: Range<usize>,
    kept: Range<usize>,
}

fn windows(rows: usize) -> Vec<Window> {
    let last = rows.saturating_sub(WINDOW);
    let starts: Vec<usize> = (0..last).step_by(STRIDE).chain([last]).collect();
    let mut kept = 0;
    let followers = starts.iter().skip(1).map(Some).chain([None]);
    let windows = starts.iter().zip(followers);
    windows
        .map(|(start, next)| {
            let heard = *start..rows.min(start + WINDOW);
            let end = next.map_or(rows, |next| (next + heard.end) / 2);
            let window = Window {
                heard,
                kept: kept..end,
            };
            kept = end;
            window
        })
        .collect()
}

/// Everything that is needed to name the music tokens of a recording.
pub struct Listener {
    encoder: Encoder,
    model: LanguageModel,
    text: Text,
    projector: Projector,
    head: Head,
}

impl Listener {
    pub fn open(language_model: &Path, folder: &Path) -> Result<Self> {
        let adapter = Source::open(folder.join(ADAPTER), 1.0)?.load()?;
        let model = LanguageModel::open(language_model, Some(adapter))?;
        let text = Text::open(language_model)?;
        let music: Vec<u32> = text.music().collect();
        Ok(Self {
            encoder: Encoder::open(&folder.join(ENCODER))?,
            head: model.rows_head(&music)?,
            projector: Projector::open(&folder.join(PROJECTOR))?,
            model,
            text,
        })
    }

    fn embed(&self, text: &str) -> Result<Array> {
        let ids = self.text.encode(text)?;
        self.model
            .embed(&Array::from_slice(&ids, &[1, ids.len() as i32]))
    }

    /// Text and latents as the model reads them: the recording as the question, and again as
    /// the place of the answer.
    fn prompt(&self, latents: &Array, caption: &str, lyrics: &str) -> Result<Array> {
        const PLACE: &str = "<AUDIO>";
        let user = format!("# Caption\n{caption}\n\n# Lyric\n{lyrics}\n\n# Audio\n{PLACE}");
        let chat = plan::chat(&user);
        let (before, after) = chat
            .rsplit_once(PLACE)
            .context("The prompt has no place for the recording")?;
        let (question, answer) = self.projector.forward(latents)?;
        let (before, after) = (self.embed(before)?, self.embed(&format!("{after}\n"))?);
        Ok(ops::concatenate(&[before, question, after, answer], 1)?)
    }

    fn read(&self, sequence: &mut Sequence, rows: &Array) -> Result<Array> {
        let mut hidden = Vec::new();
        for start in (0..rows.dim(1)).step_by(PREFILL as usize) {
            let end = rows.dim(1).min(start + PREFILL);
            let part = rows.index((.., start..end, ..));
            let piece = self.model.forward_rows(sequence, part, &[], true)?;
            eval(sequence.arrays().chain([&piece.hidden]))?;
            hidden.push(piece.hidden);
        }
        Ok(ops::concatenate(&hidden, 1)?)
    }

    /// The most likely codes for the rows of one window.
    fn window(&self, latents: &Array, caption: &str, lyrics: &str) -> Result<Vec<u32>> {
        let prompt = self.prompt(latents, caption, lyrics)?;
        let hidden = self.read(&mut self.model.sequence(), &prompt)?;
        let hidden = hidden.index((0, -latents.dim(0).., ..));
        let mut codes = Vec::new();
        for start in (0..hidden.dim(0)).step_by(PREFILL as usize) {
            let end = hidden.dim(0).min(start + PREFILL);
            let part = hidden.index((start..end, ..)).as_dtype(Dtype::Float32)?;
            let scores = self.model.score(&self.head, &part)?.rows;
            let scores = scores.context("The head has no rows")?;
            let best = ops::indexing::argmax_axis(&scores, -1, None)?;
            eval([&best])?;
            codes.extend(best.as_slice::<u32>());
        }
        Ok(codes)
    }

    /// The music tokens of a recording, 25 per second. Its description and lyrics help to hear it.
    pub fn codes(&self, recording: Stereo, caption: &str, lyrics: &str) -> Result<Vec<u32>> {
        self.name(&self.encoder.encode(recording)?, caption, lyrics)
    }

    /// One code for every row of latents.
    fn name(&self, latents: &Array, caption: &str, lyrics: &str) -> Result<Vec<u32>> {
        let mut codes = Vec::new();
        for Window { heard, kept } in windows(latents.dim(0) as usize) {
            let part = latents.index((heard.start as i32..heard.end as i32, ..));
            let named = self.window(&part, caption, lyrics)?;
            codes.extend(&named[kept.start - heard.start..kept.end - heard.start]);
            mlx_rs::memory::clear_cache()?;
        }
        Ok(codes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_recordings_are_joined_in_the_middle_of_the_overlap() {
        let window = |heard, kept| Window { heard, kept };
        assert_eq!(windows(500), [window(0..500, 0..500)]);
        assert_eq!(windows(5000), [window(0..5000, 0..5000)]);
        let joined = [window(0..5000, 0..4500), window(4000..9000, 4500..9000)];
        assert_eq!(windows(9000), joined);
        let kept: usize = windows(9100).iter().map(|window| window.kept.len()).sum();
        assert_eq!(kept, 9100);
    }
}
