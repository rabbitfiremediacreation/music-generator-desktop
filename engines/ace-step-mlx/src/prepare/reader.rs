//! Reads description and lyrics: a language model first, then the encoders of ACE-Step.

use super::{transformer::Transformer, words::Words};
use crate::{
    base::Base,
    gguf::Gguf,
    model::{
        self,
        weights::{Matrix, Projection, Weights, PRECISION},
    },
};
use anyhow::Result;
use mlx_rs::{error, ops, ops::indexing::IndexOp, Array};

const READER_DEPTH: usize = 28;
const LYRICS_DEPTH: usize = 8;
const TIMBRE_DEPTH: usize = 4;

pub struct Reader {
    words: Words,
    /// Embeddings of all tokens.
    table: Array,
    language: Transformer,
    description: Matrix,
    lyrics_input: Projection,
    lyrics: Transformer,
    /// What the model reads instead of a voice to imitate, the same for every recording.
    timbre: Array,
}

/// Only given for the larger models. They read the timbre with a learned token in front, and so
/// does the engine of the app. The files of the others hold an unused one.
const TIMBRE_TOKEN_MARK: &str = "acestep.encoder_hidden_size";

/// The timbre of silence, which is the first thing its encoder returns.
pub fn timbre(weights: &Weights) -> Result<Array> {
    let input = Projection::load(weights, "encoder.timbre_encoder.embed_tokens")?;
    let encoder = Transformer::load(weights, "encoder.timbre_encoder.", TIMBRE_DEPTH)?;
    let silence = model::silence(weights)?.index((.., ..1));
    let mut read = input.forward(&silence)?;
    if weights.number(TIMBRE_TOKEN_MARK).is_some() {
        let token = weights.take("encoder.timbre_encoder.special_token")?;
        read = ops::concatenate(&[&token, &read], 1)?;
    }
    let timbre = encoder.forward(read, |_| None)?.index((.., ..1));
    timbre.eval()?;
    Ok(timbre)
}

/// Every token reads itself and the ones before it.
fn causal(length: i32) -> error::Result<Array> {
    ops::tri::<bool>(length, None, None)
}

impl Reader {
    pub fn open(base: &Base) -> Result<Self> {
        let reader = &Weights::open(&base.text_encoder, PRECISION)?;
        let encoders = &Weights::open(&base.decoder, PRECISION)?;
        Ok(Self {
            words: Words::open(&mut Gguf::open(&base.text_encoder)?)?,
            table: reader.take("embed_tokens.weight")?,
            language: Transformer::load(reader, "", READER_DEPTH)?,
            description: Matrix::load(encoders, "encoder.text_projector")?,
            lyrics_input: Projection::load(encoders, "encoder.lyric_encoder.embed_tokens")?,
            lyrics: Transformer::load(encoders, "encoder.lyric_encoder.", LYRICS_DEPTH)?,
            timbre: timbre(encoders)?,
        })
    }

    /// Embeddings of the tokens of `text`, `[1, tokens, width]`.
    fn embed(&self, text: &str) -> Result<Array> {
        let tokens = self.words.encode(text)?;
        let ids = Array::from_slice(&tokens, &[1, tokens.len() as i32]);
        Ok(self.table.index(&ids))
    }

    pub fn read(&self, description: &str, lyrics: &str) -> Result<Array> {
        let description = self.embed(description)?;
        let mask = causal(description.dim(1))?;
        let description = self.language.forward(description, |_| Some(&mask))?;
        let description = self.description.forward(&description)?;

        let lyrics = self.lyrics_input.forward(&self.embed(lyrics)?)?;
        let mask = model::window(lyrics.dim(1))?;
        let lyrics = self
            .lyrics
            .forward(lyrics, |index| model::mask(index, &mask))?;
        Ok(ops::concatenate(&[&lyrics, &self.timbre, &description], 1)?)
    }
}
