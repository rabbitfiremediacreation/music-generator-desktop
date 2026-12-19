//! The tokenizer and the token ids the stages are built around.

use crate::model::dit::MUSIC_TOKENS;
use anyhow::{ensure, Context, Result};
use std::{ops::Range, path::Path};
use tokenizers::Tokenizer;

pub struct Text {
    tokenizer: Tokenizer,
    music: Range<u32>,
    stops: [u32; 2],
    plan_end: u32,
}

impl Text {
    pub fn open(directory: &Path) -> Result<Self> {
        let path = directory.join("tokenizer.json");
        let tokenizer = Tokenizer::from_file(&path)
            .map_err(anyhow::Error::msg)
            .with_context(|| format!("Could not read {}", path.display()))?;
        let id = |token: &str| {
            tokenizer
                .token_to_id(token)
                .with_context(|| format!("The tokenizer lacks {token}"))
        };
        let (first, last) = (id("<|00000|>")?, id("<|32767|>")?);
        ensure!(
            last - first + 1 == MUSIC_TOKENS,
            "The music tokens are not contiguous"
        );
        let stops = [id("<|endoftext|>")?, id("<|im_end|>")?];
        let plan_end = id("</think>")?;
        Ok(Self {
            music: first..last + 1,
            stops,
            plan_end,
            tokenizer,
        })
    }

    pub fn encode(&self, text: &str) -> Result<Vec<u32>> {
        let encoding = self
            .tokenizer
            .encode_fast(text, false)
            .map_err(anyhow::Error::msg)?;
        Ok(encoding.get_ids().to_vec())
    }

    pub fn decode(&self, ids: &[u32]) -> Result<String> {
        self.tokenizer
            .decode(ids, false)
            .map_err(anyhow::Error::msg)
    }

    pub fn plan_end(&self) -> u32 {
        self.plan_end
    }

    /// The tokens that end a stage.
    pub fn stops(&self) -> [u32; 2] {
        self.stops
    }

    pub fn music(&self) -> Range<u32> {
        self.music.clone()
    }

    /// The codes the diffusion transformer reads for the music tokens among `ids`.
    pub fn codes(&self, ids: &[u32]) -> Vec<u32> {
        ids.iter()
            .filter(|id| self.music.contains(id))
            .map(|id| id - self.music.start)
            .collect()
    }
}
