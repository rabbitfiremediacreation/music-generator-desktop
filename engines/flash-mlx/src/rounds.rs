//! One sampling call of a stage: read the prompt, then write in speculative rounds.
//!
//! A round lets the draft model propose a few tokens, runs the language model over them once
//! and keeps the proposals it agrees with, so the result is distributed exactly as if the
//! language model had written alone. Random numbers are drawn in the order of
//! `mlx_dspark.generate.speculative_generate`, which makes the tokens repeat the official
//! runtime's for the same seed as long as the models compute the same numbers.

use crate::{
    model::{
        drafter::{Context, Drafter, Proposer},
        language::{Head, LanguageModel, Sequence},
    },
    sampling::{penalize, Random, Sampling},
};
use anyhow::{Context as _, Result};
use mlx_rs::{
    ops,
    ops::indexing::IndexOp,
    transforms::{async_eval, eval},
    Array, Dtype,
};

/// Longest part of a prompt computed at once.
const PREFILL: usize = 2048;

/// The tokens a stage can write.
pub enum Scope {
    /// Every token the head does not rule out.
    Every(Head),
    /// Only `ids`, ascending. Both models then score these rows alone.
    Rows {
        ids: Vec<u32>,
        tokens: Array,
        head: Head,
        proposer: Proposer,
    },
}

impl Scope {
    pub fn rows(model: &LanguageModel, drafter: &Drafter, mut ids: Vec<u32>) -> Result<Self> {
        ids.sort_unstable();
        let tokens = Array::from_slice(&ids, &[ids.len() as i32]);
        Ok(Self::Rows {
            head: model.rows_head(&ids)?,
            proposer: drafter.rows(&tokens)?,
            tokens,
            ids,
        })
    }

    fn head(&self) -> &Head {
        match self {
            Self::Every(head) | Self::Rows { head, .. } => head,
        }
    }

    /// Token ids of positions in the scores.
    fn tokens(&self, positions: &Array) -> Result<Array> {
        Ok(match self {
            Self::Every(_) => positions.as_dtype(Dtype::Uint32)?,
            Self::Rows { tokens, .. } => tokens.index(positions),
        })
    }

    /// Positions of earlier tokens in the scores.
    fn positions(&self, tokens: &[u32]) -> Result<Vec<u32>> {
        match self {
            Self::Every(_) => Ok(tokens.to_vec()),
            Self::Rows { ids, .. } => tokens
                .iter()
                .map(|token| {
                    let position = ids.binary_search(token).ok();
                    position
                        .map(|position| position as u32)
                        .context("An earlier token is outside the stage's vocabulary")
                })
                .collect(),
        }
    }
}

/// What a stage may write and how many tokens a round proposes.
pub struct Stage {
    pub scope: Scope,
    pub draft: usize,
}

pub struct Call<'a> {
    /// The prompt and everything the stage has written before this call.
    pub prompt: &'a [u32],
    /// What the stage has written before this call, for the repetition penalty.
    pub earlier: &'a [u32],
    /// How the stage chooses among the likely tokens.
    pub sampling: Sampling,
    /// Most tokens to write.
    pub limit: usize,
    pub seed: u64,
    /// Tokens that end the stage.
    pub ends: &'a [u32],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    /// An end token was written or the listener asked to stop.
    Stopped,
    Limit,
}

/// The last tokens of a stage, as the repetition penalty sees them.
struct Recent {
    tokens: Vec<u32>,
    window: Option<usize>,
}

impl Recent {
    fn new(sampling: &Sampling, earlier: &[u32]) -> Self {
        let window = sampling.penalizes().then_some(sampling.window);
        let mut recent = Self {
            tokens: Vec::new(),
            window,
        };
        recent.add(earlier);
        recent
    }

    fn add(&mut self, tokens: &[u32]) {
        if let Some(window) = self.window {
            self.tokens.extend(tokens);
            let surplus = self.tokens.len().saturating_sub(window);
            self.tokens.drain(..surplus);
        }
    }
}

/// What one round proposed and how the target judged it, still to be computed.
struct Round {
    drafted: Array,
    accepted: Array,
    next: Array,
    taps: Array,
}

/// What both models remember of the tokens so far.
struct Memory {
    sequence: Sequence,
    context: Context,
}

pub struct Speculator<'a> {
    pub model: &'a LanguageModel,
    pub drafter: &'a Drafter,
}

impl Speculator<'_> {
    /// Write after `call.prompt`. `written` gets each group of new tokens and returns whether
    /// to stop. The tokens of the last group may reach past the limit's end token.
    pub fn write(
        &self,
        stage: &Stage,
        call: &Call,
        mut written: impl FnMut(&[u32]) -> Result<bool>,
    ) -> Result<End> {
        let mut random = Random::new(call.seed)?;
        let mut memory = Memory {
            sequence: self.model.sequence(),
            context: self.drafter.context(),
        };
        let hidden = self.read(&mut memory, call.prompt)?;
        let scores = self.model.score(stage.scope.head(), &hidden)?.every;
        let probabilities = call.sampling.target(&scores.index(0))?;
        let first = random.choose(&probabilities.index(0))?;
        let mut pending = first.item_exact::<u32>();
        async_eval(memory.context.arrays())?;
        let mut recent = Recent::new(&call.sampling, call.earlier);
        recent.add(&[pending]);
        let mut count = 1;
        let mut stop = written(&[pending])?;
        while count < call.limit && !call.ends.contains(&pending) && !stop {
            let offset = memory.sequence.position();
            let earlier = stage.scope.positions(&recent.tokens)?;
            let round = self.round(
                stage,
                &call.sampling,
                &mut memory,
                &mut random,
                pending,
                &earlier,
            )?;
            let drafted = round.drafted.as_dtype(Dtype::Uint32)?;
            eval([&round.accepted, &round.next, &drafted])?;
            let accepted = round.accepted.item_exact::<i32>();
            self.model.keep(&mut memory.sequence, accepted + 1)?;
            let kept = round.taps.index((.., ..accepted + 1, ..));
            self.drafter.extend(&mut memory.context, &kept, offset)?;
            async_eval(memory.context.arrays())?;

            let mut group = drafted.as_slice::<u32>()[..accepted as usize].to_vec();
            group.push(round.next.item_exact::<u32>());
            let end = group
                .iter()
                .position(|token| call.ends.contains(token))
                .map_or(group.len(), |position| position + 1);
            group.truncate(end.min(call.limit - count));
            count += group.len();
            recent.add(&group);
            pending = *group.last().expect("a round writes at least one token");
            stop = written(&group)?;
        }
        Ok(
            match stop || call.ends.contains(&pending) || count < call.limit {
                true => End::Stopped,
                false => End::Limit,
            },
        )
    }

    /// Run the prompt through both models. Returns the last position's hidden state.
    fn read(&self, memory: &mut Memory, prompt: &[u32]) -> Result<Array> {
        let Memory { sequence, context } = memory;
        let mut last = None;
        let parts = prompt.chunks(PREFILL).count();
        for (index, part) in prompt.chunks(PREFILL).enumerate() {
            let offset = sequence.position();
            let tokens = Array::from_slice(part, &[1, part.len() as i32]);
            let piece = self
                .model
                .forward(sequence, &tokens, self.drafter.taps(), true)?;
            self.drafter.extend(context, &piece.taps, offset)?;
            if index + 1 < parts {
                eval(sequence.arrays().chain(context.arrays()))?;
                mlx_rs::memory::clear_cache()?;
            }
            last = Some(piece.hidden.index((.., -1.., ..)));
        }
        last.context("The language model needs a prompt")
    }

    /// Propose after `pending`, check the proposal and leave the decision to be computed.
    fn round(
        &self,
        stage: &Stage,
        sampling: &Sampling,
        memory: &mut Memory,
        random: &mut Random,
        pending: u32,
        earlier: &[u32],
    ) -> Result<Round> {
        let Memory { sequence, context } = memory;
        let proposer = match &stage.scope {
            Scope::Every(_) => self.drafter.every(),
            Scope::Rows { proposer, .. } => proposer,
        };
        let count = stage.draft.clamp(1, self.drafter.block());
        let hidden = self
            .drafter
            .draft(context, pending, sequence.position(), count)?;
        let base = proposer.scores(&hidden)?;
        let mut previous = Array::from_slice(&[pending], &[1]);
        let (mut positions, mut tokens, mut proposed) = (Vec::new(), Vec::new(), Vec::new());
        for index in 0..count as i32 {
            let mut scores =
                base.index((index..index + 1, ..)) + self.drafter.bias(proposer, &previous)?;
            if sampling.penalizes() {
                let so_far = match positions.is_empty() {
                    true => None,
                    false => Some(ops::concatenate(&positions, 0)?),
                };
                scores = penalize(&scores, earlier, so_far.as_ref(), sampling, index)?;
            }
            let likely = sampling.likely(&scores)?;
            let position = random.choose(&likely.index(0))?.reshape(&[1])?;
            previous = stage.scope.tokens(&position)?;
            positions.push(position);
            tokens.push(previous.clone());
            proposed.push(likely);
        }
        let drafted = ops::concatenate(&tokens, 0)?;
        async_eval([&drafted])?;
        let anchor = Array::from_slice(&[pending], &[1]).as_dtype(drafted.dtype())?;
        let checked = ops::concatenate(&[anchor, drafted.clone()], 0)?.reshape(&[1, -1])?;
        let piece = self
            .model
            .forward(sequence, &checked, self.drafter.taps(), false)?;
        let scores = self.model.score(stage.scope.head(), &piece.hidden)?;
        let mut scores = scores.rows.unwrap_or(scores.every).index(0);
        let positions = ops::concatenate(&positions, 0)?;
        if sampling.penalizes() {
            scores = penalize(&scores, earlier, Some(&positions), sampling, 0)?;
        }
        let target = sampling.target(&scores)?;
        let proposed = ops::concatenate(&proposed, 0)?;
        let (accepted, next) = random.accept(&target, &positions, &proposed)?;
        Ok(Round {
            drafted,
            accepted,
            next: stage.scope.tokens(&next.reshape(&[1])?)?,
            taps: piece.taps,
        })
    }
}
