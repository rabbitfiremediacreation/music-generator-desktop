//! A recording as the token sequence the engine would have written for it.

use crate::{
    plan::{self, Given, TOKENS_PER_SECOND},
    tokens::Text,
};
use anyhow::Result;
use sha2::{Digest, Sha256};
use training_kit::request::Item;

/// The texts in front of the music: description, lyrics and plan, without a score.
fn prompt(item: &Item, trigger: &str, codes: usize) -> String {
    let caption = item.caption.trim();
    let described = match trigger {
        "" => caption.to_owned(),
        trigger => format!("{trigger}, {caption}"),
    };
    let given = Given {
        bpm: item.bpm.map(f64::from),
        keyscale: item.key.clone(),
        language: item.known_language().map(str::to_owned),
        duration: Some((codes as f64 / TOKENS_PER_SECOND).round()),
        ..Default::default()
    };
    let chat = plan::chat_prompt(&described, item.lyrics.trim(), false);
    // The model writes the plan itself and does not know the trigger word there.
    format!("{chat}{}\n\n", plan::written(caption, &given))
}

/// All tokens of a song: the prompt, its music and the token that ends it.
pub struct Song {
    ids: Vec<u32>,
    /// Tokens of the prompt.
    given: usize,
}

/// A stretch of a song: `past`, then what the model reads and what it should write.
pub struct Stretch<'a> {
    pub past: &'a [u32],
    pub read: &'a [u32],
    pub wanted: &'a [u32],
}

impl Song {
    pub fn new(text: &Text, item: &Item, trigger: &str, codes: &[u32]) -> Result<Self> {
        let mut ids = text.encode(&prompt(item, trigger, codes.len()))?;
        let given = ids.len();
        let first = text.music().start;
        let [_, end] = text.stops();
        ids.extend(codes.iter().map(|code| first + code));
        ids.push(end);
        Ok(Self { ids, given })
    }

    /// Add everything a training reads of this song to `hash`.
    pub fn identify(&self, hash: &mut Sha256) {
        hash.update((self.given as u64).to_le_bytes());
        hash.update((self.ids.len() as u64).to_le_bytes());
        self.ids.iter().for_each(|id| hash.update(id.to_le_bytes()));
    }

    /// Tokens the model can learn to write.
    pub fn len(&self) -> usize {
        self.ids.len() - self.given
    }

    /// Up to `length` of these tokens from `start` on.
    pub fn stretch(&self, start: usize, length: usize) -> Stretch<'_> {
        let first = self.given + start;
        let last = self.ids.len().min(first + length);
        Stretch {
            past: &self.ids[..first - 1],
            read: &self.ids[first - 1..last - 1],
            wanted: &self.ids[first..last],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_prompt_is_the_one_the_engine_writes_without_a_score() {
        let item = json!({
            "audio": "/a.wav", "caption": "a calm melody", "bpm": 92, "key": "A minor"
        });
        let prompt = prompt(&serde_json::from_value(item).unwrap(), "zqblip", 510);
        let chat = plan::chat_prompt("zqblip, a calm melody", "", false);
        let plan = prompt.strip_prefix(&chat).unwrap();
        assert_eq!(
            plan,
            "<think>\nbpm: 92\ncaption: a calm melody\nduration: 20\nkeyscale: A minor\n</think>\n\n"
        );
    }

    #[test]
    fn every_token_of_the_music_and_its_end_is_wanted_once() {
        let song = Song {
            ids: (0..10).collect(),
            given: 4,
        };
        assert_eq!(song.len(), 6);
        let stretch = song.stretch(0, 4);
        assert_eq!(stretch.past, [0, 1, 2]);
        assert_eq!(stretch.read, [3, 4, 5, 6]);
        assert_eq!(stretch.wanted, [4, 5, 6, 7]);
        let rest = song.stretch(4, 4);
        assert_eq!((rest.read, rest.wanted), (&[7, 8][..], &[8, 9][..]));
    }
}
