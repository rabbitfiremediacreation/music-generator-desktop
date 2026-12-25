//! Reads description and lyrics: a language model first, then the encoders of ACE-Step.

use super::{transformer::Transformer, Files};
use crate::model::{
    self,
    weights::{Projection, Weights},
};
use anyhow::{anyhow, Result};
use mlx_rs::{error, ops, ops::indexing::IndexOp, Array, Dtype};
use tokenizers::Tokenizer;

const PRECISION: Dtype = Dtype::Bfloat16;
const READER_DEPTH: usize = 28;
const LYRICS_DEPTH: usize = 8;
const TIMBRE_DEPTH: usize = 4;

pub struct Reader {
    tokenizer: Tokenizer,
    /// Embeddings of all tokens.
    table: Array,
    language: Transformer,
    description: Array,
    lyrics_input: Projection,
    lyrics: Transformer,
    /// What the model reads instead of a voice to imitate, the same for every recording.
    timbre: Array,
}

/// The timbre of silence.
fn timbre(weights: &mut Weights, silence: &Array) -> Result<Array> {
    let input = Projection::load(weights, "encoder.timbre_encoder.embed_tokens")?;
    let encoder = Transformer::load(weights, "encoder.timbre_encoder.", TIMBRE_DEPTH)?;
    let timbre = encoder.forward(input.forward(silence)?.as_dtype(PRECISION)?, |_| None)?;
    timbre.eval()?;
    Ok(timbre)
}

/// Every token reads itself and the ones before it.
fn causal(length: i32) -> error::Result<Array> {
    ops::tri::<bool>(length, None, None)
}

impl Reader {
    pub fn open(files: &Files) -> Result<Self> {
        let tokenizer = Tokenizer::from_file(files.tokenizer);
        let mut reader = Weights::open(files.reader, PRECISION)?;
        let mut encoders = Weights::open(files.model, PRECISION)?;
        Ok(Self {
            tokenizer: tokenizer.map_err(|error| anyhow!("{error}"))?,
            table: reader.take("embed_tokens.weight")?,
            language: Transformer::load(&mut reader, "", READER_DEPTH)?,
            description: encoders.take("encoder.text_projector.weight")?,
            lyrics_input: Projection::load(&mut encoders, "encoder.lyric_encoder.embed_tokens")?,
            lyrics: Transformer::load(&mut encoders, "encoder.lyric_encoder.", LYRICS_DEPTH)?,
            timbre: timbre(&mut encoders, &files.silence.frames(1)?)?,
        })
    }

    /// Embeddings of the tokens of `text`, `[1, tokens, width]`.
    fn embed(&self, text: &str) -> Result<Array> {
        let tokens = self.tokenizer.encode(text, true);
        let tokens = tokens.map_err(|error| anyhow!("{error}"))?;
        let ids = Array::from_slice(tokens.get_ids(), &[1, tokens.len() as i32]);
        Ok(self.table.index(&ids))
    }

    pub fn read(&self, description: &str, lyrics: &str) -> Result<Array> {
        let description = self.embed(description)?;
        let mask = causal(description.dim(1))?;
        let description = self.language.forward(description, |_| Some(&mask))?;
        let description = description.matmul(self.description.t())?;

        let lyrics = self.embed(lyrics)?.as_dtype(Dtype::Float32)?;
        let lyrics = self.lyrics_input.forward(&lyrics)?.as_dtype(PRECISION)?;
        let mask = model::window(lyrics.dim(1))?;
        let lyrics = self
            .lyrics
            .forward(lyrics, |index| model::mask(index, &mask))?;
        Ok(ops::concatenate(&[&lyrics, &self.timbre, &description], 1)?)
    }
}
