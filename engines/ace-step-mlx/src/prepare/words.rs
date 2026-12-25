//! Cuts texts into the tokens of the language model. Its file holds all tokens and how they are
//! joined. The rules around them are those of the published `tokenizer.json`.

use crate::gguf::Gguf;
use anyhow::{Context, Error, Result};
use tokenizers::{
    models::bpe::BPE,
    normalizers::NFC,
    pre_tokenizers::{
        byte_level::ByteLevel,
        sequence::Sequence,
        split::{Split, SplitPattern},
    },
    AddedToken, SplitDelimiterBehavior, Tokenizer,
};

/// Ends every text. The file only lists the tokens before it.
const END: &str = "<|endoftext|>";
const WORDS: &str = r"(?i:'s|'t|'re|'ve|'m|'ll|'d)|[^\r\n\p{L}\p{N}]?\p{L}+|\p{N}| ?[^\s\p{L}\p{N}]+[\r\n]*|\s*[\r\n]+|\s+(?!\S)|\s+";

pub struct Words {
    tokenizer: Tokenizer,
    end: u32,
}

/// Pairs of tokens, separated by a space in the file.
fn pair(merge: &str) -> Result<(String, String)> {
    let (left, right) = merge.split_once(' ').context("A merge is not a pair")?;
    Ok((left.into(), right.into()))
}

impl Words {
    pub fn open(file: &mut Gguf) -> Result<Self> {
        let tokens = file.take_list("tokenizer.ggml.tokens")?;
        let merges = file.take_list("tokenizer.ggml.merges")?;
        Self::new(tokens, &merges)
    }

    fn new(tokens: Vec<String>, merges: &[String]) -> Result<Self> {
        let merges = merges.iter().map(|merge| pair(merge));
        let model = BPE::new(
            tokens.into_iter().zip(0..).collect(),
            merges.collect::<Result<_>>()?,
        );
        let words = SplitPattern::Regex(WORDS.into());
        let words = Split::new(words, SplitDelimiterBehavior::Isolated, false);
        let words = words.map_err(Error::msg)?;
        let bytes = ByteLevel::new(false, false, false);
        let mut tokenizer = Tokenizer::new(model);
        tokenizer
            .with_normalizer(Some(NFC))
            .with_pre_tokenizer(Some(Sequence::new(vec![words.into(), bytes.into()])));
        tokenizer.add_special_tokens(&[AddedToken::from(END, true)]);
        let end = tokenizer.token_to_id(END);
        Ok(Self {
            end: end.context("The tokenizer has no end")?,
            tokenizer,
        })
    }

    pub fn encode(&self, text: &str) -> Result<Vec<u32>> {
        let tokens = self.tokenizer.encode_fast(text, false);
        let mut tokens = tokens.map_err(Error::msg)?.get_ids().to_vec();
        tokens.push(self.end);
        Ok(tokens)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_joined_from_bytes_and_every_text_ends() {
        let tokens = ["a", "b", "Ġ", "ab", "Ġab"].map(String::from).to_vec();
        let merges = ["a b", "Ġ ab"].map(String::from);
        let words = Words::new(tokens, &merges).unwrap();
        assert_eq!(words.encode("ab ab").unwrap(), [3, 4, 5]);
        assert_eq!(words.encode("b<|endoftext|>").unwrap(), [1, 5, 5]);
    }
}
