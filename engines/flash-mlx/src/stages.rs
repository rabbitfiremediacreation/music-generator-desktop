//! From the request to music tokens: plan, optional score, music.
//!
//! Follows `acemusic/lm/stages.py`: the same prompts, seeds, limits and repairs, and a state
//! that can be saved after every step and continued later.

use crate::{
    guard::RepeatGuard,
    model::{
        drafter::Drafter,
        language::{LanguageModel, CONTEXT},
        lora::Pairs,
    },
    plan::{self, Given, Plan, MAX_SECONDS, TOKENS_PER_SECOND},
    rounds::{Call, End, Scope, Speculator, Stage},
    sampling::{Sampling, Stages},
    score,
    tokens::Text,
    transpose::{shift_vocal, transpose},
};
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

const PLAN_LIMIT: usize = 1024;
const PLAN_ATTEMPTS: u64 = 5;
const PLAN_SEED_STRIDE: u64 = 1_000_003;
const SCORE_LIMIT: usize = 8192;
const PLAN_END: &str = "</think>";
const SCORE_END: &str = "</abc>";
const STUCK_RECOVERIES: u64 = 3;
/// Tokens a round proposes: measured by the publisher for one song at a time.
const TEXT_DRAFT: usize = 7;
const MUSIC_DRAFT: usize = 4;
const MAX_SEMITONES: i32 = 12;
const MAX_OCTAVES: i32 = 2;

/// One song with the field names of the publisher's service.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Song {
    pub caption: String,
    #[serde(default)]
    pub lyrics: String,
    pub seed: u64,
    /// Let the model write a score first. A given `score` replaces it.
    #[serde(default = "yes", alias = "abc")]
    pub compose: bool,
    pub score: Option<String>,
    /// Move a given score to another key before it is used; the moved score is what is kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score_semitones: Option<i32>,
    /// Move the sung voice of a given score by octaves, kept the same way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score_octaves: Option<i32>,
    /// Stands in the plan in place of the description the model writes there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_caption: Option<String>,
    /// Let the prompts after the plan quote `plan_caption` in place of `caption`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plan_caption_prompt: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sampling: Option<Stages>,
    /// Upper limit when the model chooses the length.
    pub max_duration: Option<f64>,
    #[serde(flatten)]
    pub given: Given,
}

fn yes() -> bool {
    true
}

impl Song {
    /// A given score is cut to complete bars and fixes the plan values the request leaves open.
    pub fn prepared(mut self) -> Result<Self> {
        self.caption = self.caption.trim().to_owned();
        self.lyrics = self.lyrics.trim().to_owned();
        ensure!(!self.caption.is_empty(), "The song needs a description");
        self.max_duration = self.max_duration.map(|seconds| seconds.min(MAX_SECONDS));
        self.given.duration = self
            .given
            .duration
            .map(|seconds| self.longest().min(seconds));
        self.prepare_plan_caption()?;
        self.sampling().validate()?;
        let semitones = self.score_semitones.take().unwrap_or(0);
        ensure!(
            semitones.abs() <= MAX_SEMITONES,
            "score_semitones must be a whole number from -12 to 12"
        );
        let octaves = self.score_octaves.take().unwrap_or(0);
        ensure!(
            octaves.abs() <= MAX_OCTAVES,
            "score_octaves must be a whole number from -2 to 2"
        );
        if let Some(written) = self.score.take() {
            let moved = shift_vocal(&transpose(written.trim(), semitones), octaves);
            let written = format!("{moved}\n");
            let complete = score::complete_bars(&written)
                .context("The musical score needs a K: header and at least one complete bar")?;
            self.given = self.given.or(score::given(complete));
            self.score = Some(complete.to_owned());
            self.compose = true;
        }
        Ok(self)
    }

    fn prepare_plan_caption(&mut self) -> Result<()> {
        let caption = self.plan_caption.take().unwrap_or_default();
        self.plan_caption = plan::usable_caption(&caption)?;
        if self.plan_caption_prompt {
            ensure!(
                self.plan_caption.is_some(),
                "plan_caption_prompt needs plan_caption"
            );
            self.ensure_later_prompt_fits()?;
        }
        Ok(())
    }

    pub fn sampling(&self) -> Stages {
        self.sampling.unwrap_or_default()
    }

    pub fn longest(&self) -> f64 {
        self.max_duration.unwrap_or(MAX_SECONDS).min(MAX_SECONDS)
    }

    fn chat(&self, with_score: bool) -> String {
        plan::chat_prompt(&self.caption, &self.lyrics, with_score)
    }

    /// The description that the stages after the plan read.
    fn later_caption(&self) -> &str {
        match &self.plan_caption {
            Some(caption) if self.plan_caption_prompt => caption,
            _ => &self.caption,
        }
    }

    /// The prompt of the stages after the plan.
    fn later_chat(&self, with_score: bool) -> String {
        plan::chat_prompt(self.later_caption(), &self.lyrics, with_score)
    }

    /// Refuse texts that the stages after the plan would read only in part. The app recognises
    /// the reason by its words.
    pub fn ensure_later_prompt_fits(&self) -> Result<()> {
        ensure!(
            plan::fits_prompt(self.later_caption(), &self.lyrics),
            "The description and lyrics must fit 4096 characters with their headings"
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    #[default]
    Plan,
    Score,
    Music,
}

/// Where the language model stands in one song. Saved, it continues after a pause or restart.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct State {
    pub step: Step,
    /// The prompt of the current step.
    pub prefix: Vec<u32>,
    /// What the current step has written.
    pub ids: Vec<u32>,
    /// Music codes for the diffusion transformer, 25 per second.
    pub music: Vec<u32>,
    #[serde(default)]
    attempt: u64,
    #[serde(default)]
    recoveries: u64,
    /// Music tokens of an earlier version that the music step goes on from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    kept: Vec<u32>,
    /// The closed plan as the later prompts quote it.
    pub plan: Option<String>,
    /// The score with its final line break, without the end mark.
    pub score: Option<String>,
    #[serde(default)]
    pub complete: bool,
}

impl State {
    /// Go back to the first `frames` music codes for a new take: the model writes on from
    /// there. `music` is the range of the music tokens among the written ids.
    pub fn rewind(&mut self, frames: usize, music: std::ops::Range<u32>) -> Result<()> {
        ensure!(
            self.step == Step::Music && frames <= self.music.len(),
            "A retake needs music up to its cut"
        );
        let codes = self.ids.iter().scan(0, |count, id| {
            let before = *count;
            *count += usize::from(music.contains(id));
            Some(before)
        });
        let kept = codes.take_while(|before| *before < frames).count();
        self.ids.truncate(kept);
        self.music.truncate(frames);
        self.complete = false;
        Ok(())
    }
}

pub enum Event<'a> {
    /// The state can be continued from here.
    Checkpoint(&'a State),
    Step(Step),
    Planned(&'a Plan),
    /// The score so far.
    Score(&'a str),
    /// New music codes; `limit` is the most the song can get.
    Music {
        codes: &'a [u32],
        limit: usize,
    },
    Warning(String),
}

pub trait Listener {
    /// Whether to stop writing after the current round.
    fn cancelled(&self) -> bool;
    fn event(&mut self, event: Event) -> Result<()>;
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Complete,
    Paused,
}

/// How a step's sampling ended.
/// One sampling pass of a step: where it ends and how much it may write.
struct Pass<'a> {
    stage: &'a Stage,
    sampling: Sampling,
    mark: Option<&'a str>,
    seed: u64,
    limit: usize,
}

#[derive(PartialEq)]
enum Ended {
    /// The text that closes a plan or score was written.
    Mark,
    /// An end token was written.
    Token,
    Limit,
    Paused,
}

/// The language model, its draft model and tokenizer, released together.
pub struct Composer {
    model: LanguageModel,
    drafter: Drafter,
    text: Text,
    plan: Stage,
    score: Stage,
    music: Stage,
}

impl Composer {
    /// `drafter` is the folder of the draft model; it is quantized to `bits` like the model.
    /// `adapter` changes the language model only.
    pub fn open(
        directory: &Path,
        drafter: &Path,
        bits: i32,
        adapter: Option<Pairs>,
    ) -> Result<Self> {
        let model = LanguageModel::open(directory, adapter)?;
        let text = Text::open(directory)?;
        let drafter = Drafter::open(drafter, bits)?;
        let music = text.music();
        // The plan may close with a control token, so only the music tokens are ruled out; a
        // score is plain text and leaves out every control token from `<|endoftext|>` on.
        let plan_head = model.masked_head(music.start, music.end - 1)?;
        let score_head = model.masked_head(text.stops()[0], music.end - 1)?;
        let allowed = music.clone().chain(text.stops()).collect();
        Ok(Self {
            plan: Stage {
                scope: Scope::Every(plan_head),
                draft: TEXT_DRAFT,
            },
            score: Stage {
                scope: Scope::Every(score_head),
                draft: TEXT_DRAFT,
            },
            music: Stage {
                scope: Scope::rows(&model, &drafter, allowed)?,
                draft: MUSIC_DRAFT,
            },
            model,
            drafter,
            text,
        })
    }

    pub fn text(&self) -> &Text {
        &self.text
    }

    /// Repeat one recorded sampling call of `step` and return what it writes, up to `count`.
    #[cfg(test)]
    pub fn replay(&self, step: Step, call: &Call, count: usize) -> Result<Vec<u32>> {
        let stage = match step {
            Step::Plan => &self.plan,
            Step::Score => &self.score,
            Step::Music => &self.music,
        };
        let speculator = Speculator {
            model: &self.model,
            drafter: &self.drafter,
        };
        let mut tokens = Vec::new();
        speculator.write(stage, call, |group| {
            tokens.extend(group);
            Ok(tokens.len() >= count)
        })?;
        Ok(tokens)
    }

    /// Write or continue `state` until the music is complete or the listener cancels.
    pub fn write(
        &self,
        song: &Song,
        state: &mut State,
        listener: &mut dyn Listener,
    ) -> Result<Outcome> {
        if state.prefix.is_empty() {
            state.prefix = self.text.encode(&song.chat(song.compose))?;
        }
        listener.event(Event::Checkpoint(state))?;
        let mut corrections = 0;
        while !state.complete {
            if listener.cancelled() {
                return self.paused(state, listener);
            }
            listener.event(Event::Step(state.step))?;
            let paused = match state.step {
                Step::Plan => self.plan(song, state, &mut corrections, listener)?,
                Step::Score => self.score(song, state, listener)?,
                Step::Music => self.music(song, state, listener)?,
            };
            if paused {
                return self.paused(state, listener);
            }
            listener.event(Event::Checkpoint(state))?;
        }
        Ok(Outcome::Complete)
    }

    fn paused(&self, state: &State, listener: &mut dyn Listener) -> Result<Outcome> {
        listener.event(Event::Checkpoint(state))?;
        Ok(Outcome::Paused)
    }

    /// Sample the current step. Text steps end at their mark; `guard` watches the music.
    fn sample(
        &self,
        pass: Pass,
        state: &mut State,
        listener: &mut dyn Listener,
        mut guard: Option<&mut RepeatGuard>,
    ) -> Result<Ended> {
        let Pass {
            stage,
            sampling,
            mark,
            seed,
            limit,
        } = pass;
        let stops = self.text.stops();
        // A pause can fall right after the end of a step was written.
        if let Some(last) = state.ids.last() {
            match mark {
                None if stops.contains(last) => return Ok(Ended::Token),
                Some(mark) if self.text.decode(&state.ids)?.contains(mark) => {
                    return Ok(Ended::Mark)
                }
                _ => {}
            }
        }
        let prompt = [state.prefix.as_slice(), &state.ids].concat();
        let remaining = limit
            .saturating_sub(state.ids.len())
            .min(CONTEXT.saturating_sub(prompt.len()));
        if remaining == 0 {
            return Ok(Ended::Limit);
        }
        let earlier = state.ids.clone();
        let call = Call {
            prompt: &prompt,
            earlier: &earlier,
            sampling,
            limit: remaining,
            seed,
            ends: &stops,
        };
        let music_limit = limit;
        let mut marked = false;
        let speculator = Speculator {
            model: &self.model,
            drafter: &self.drafter,
        };
        let end = speculator.write(stage, &call, |group| {
            let tripped = guard.as_ref().is_some_and(|guard| guard.tripped());
            if tripped || listener.cancelled() {
                return Ok(true);
            }
            match (mark, guard.as_deref_mut()) {
                (Some(mark), _) => {
                    let (kept, text) = self.until_mark(&state.ids, group, mark)?;
                    marked = kept.is_some();
                    state.ids.extend(kept.as_deref().unwrap_or(group));
                    if state.step == Step::Score {
                        let shown = text.strip_suffix(SCORE_END).unwrap_or(&text);
                        listener.event(Event::Score(shown))?;
                    }
                }
                (None, guard) => {
                    state.ids.extend(group);
                    state.music.extend(self.text.codes(group));
                    let released = match guard {
                        Some(guard) => guard.accept(group),
                        None => group.to_vec(),
                    };
                    listener.event(Event::Music {
                        codes: &self.text.codes(&released),
                        limit: music_limit,
                    })?;
                }
            }
            Ok(marked || guard.as_ref().is_some_and(|guard| guard.tripped()))
        });
        mlx_rs::memory::clear_cache()?;
        let end = end?;
        if guard.is_some_and(|guard| guard.tripped()) || listener.cancelled() {
            return Ok(Ended::Paused);
        }
        Ok(match (marked, end) {
            (true, _) => Ended::Mark,
            (false, End::Stopped) => Ended::Token,
            (false, End::Limit) => Ended::Limit,
        })
    }

    /// The text after `group`. If it holds `mark`: also the tokens up to the mark's end, with
    /// the text cut there. A round may write past the mark.
    fn until_mark(
        &self,
        earlier: &[u32],
        group: &[u32],
        mark: &str,
    ) -> Result<(Option<Vec<u32>>, String)> {
        let decode = |count: usize| self.text.decode(&[earlier, &group[..count]].concat());
        let mut text = decode(group.len())?;
        let Some(start) = text.find(mark) else {
            return Ok((None, text));
        };
        text.truncate(start + mark.len());
        let mut count = group.len();
        while count > 1 && decode(count - 1)?.contains(mark) {
            count -= 1;
        }
        Ok((Some(group[..count].to_vec()), text))
    }

    /// One pass over the plan. Returns whether it was paused.
    fn plan(
        &self,
        song: &Song,
        state: &mut State,
        corrections: &mut usize,
        listener: &mut dyn Listener,
    ) -> Result<bool> {
        if state.ids.is_empty() {
            if let Some(bpm) = song.given.get("bpm") {
                // The tempo is the plan's first field: it is written before the model starts.
                state.ids = self.text.encode(&format!("<think>\nbpm: {bpm}\n"))?;
                listener.event(Event::Checkpoint(state))?;
            }
        }
        let seed = song
            .seed
            .wrapping_add(state.attempt.wrapping_mul(PLAN_SEED_STRIDE));
        let ended = self.sample(
            Pass {
                stage: &self.plan,
                sampling: song.sampling().plan(),
                mark: Some(PLAN_END),
                seed,
                limit: PLAN_LIMIT,
            },
            state,
            listener,
            None,
        )?;
        if ended == Ended::Paused {
            return Ok(true);
        }
        if ended == Ended::Mark && state.ids.last() != Some(&self.text.plan_end()) {
            state.ids.push(self.text.plan_end());
        }
        match self.read_plan(song, state, corrections)? {
            Read::Closed(text, plan) => {
                listener.event(Event::Planned(&plan))?;
                state.plan = Some(text);
                self.after_plan(song, state, listener)?;
            }
            Read::Corrected(prefix) => state.ids = self.text.encode(&prefix)?,
            Read::Broken(error) => {
                state.attempt += 1;
                if state.attempt >= PLAN_ATTEMPTS {
                    return Err(error);
                }
                *corrections = 0;
                state.ids.clear();
            }
        }
        Ok(false)
    }

    fn read_plan(&self, song: &Song, state: &State, corrections: &mut usize) -> Result<Read> {
        let written = self.text.decode(&state.ids)?;
        let Some(end) = written.find(PLAN_END) else {
            return Ok(Read::Broken(anyhow::anyhow!(
                "The language model did not close the plan"
            )));
        };
        let text = &written[..end + PLAN_END.len()];
        if let Some(prefix) = plan::corrected_prefix(text, &song.given) {
            // Each pass fixes at least one field.
            *corrections += 1;
            if *corrections > Given::FIELDS {
                return Ok(Read::Broken(anyhow::anyhow!(
                    "The model did not retain the requested plan fields"
                )));
            }
            return Ok(Read::Corrected(prefix));
        }
        // The music tokens and the diffusion transformer follow a given description.
        let text = match &song.plan_caption {
            Some(caption) => plan::with_caption(text, caption),
            None => text.to_owned(),
        };
        let plan = match Plan::parse(&text) {
            Ok(plan) => plan,
            Err(error) => return Ok(Read::Broken(error)),
        };
        let seconds = plan
            .seconds(song.given.duration.is_some())
            .min(song.longest());
        if seconds == plan.duration {
            return Ok(Read::Closed(text, plan));
        }
        // The later prompts state the length that is really used.
        let text = plan::with_duration(&text, seconds);
        let plan = Plan::parse(&text)?;
        Ok(Read::Closed(text, plan))
    }

    /// Choose the step after the plan and write its prompt.
    fn after_plan(
        &self,
        song: &Song,
        state: &mut State,
        listener: &mut dyn Listener,
    ) -> Result<()> {
        let plan = state.plan.clone().context("The plan is missing")?;
        let chat = song.later_chat(song.compose);
        state.ids.clear();
        match &song.score {
            Some(score) => {
                // A given score stands where the model would write its own.
                state.score = Some(format!("{score}\n"));
                listener.event(Event::Score(score))?;
                let prompt = format!("{chat}{plan}\n<abc>\n{score}\n{SCORE_END}\n\n");
                self.start(state, Step::Music, &prompt)
            }
            None if song.compose => {
                self.start(state, Step::Score, &format!("{chat}{plan}\n<abc>\n"))
            }
            None => self.start(state, Step::Music, &format!("{chat}{plan}\n\n")),
        }
    }

    fn start(&self, state: &mut State, step: Step, prompt: &str) -> Result<()> {
        state.step = step;
        state.prefix = self.text.encode(prompt)?;
        state.ids = match step {
            Step::Music => std::mem::take(&mut state.kept),
            _ => Vec::new(),
        };
        Ok(())
    }

    /// Prepare a rewound `state` to go on past the song's old end. The prompt states the new
    /// length of `song`, and the score is written on from its last part before `seconds`. Where
    /// the score cannot be cut, the music goes on without one: the old score would end it.
    pub fn extend(&self, song: &Song, state: &mut State, seconds: f64) -> Result<()> {
        let length = song.given.duration.context("The new length is missing")?;
        let plan = state.plan.as_deref().context("The plan is missing")?;
        let plan = plan::with_duration(plan, length);
        state.kept = std::mem::take(&mut state.ids);
        let score = state.score.take();
        match score
            .as_deref()
            .and_then(|score| score::until(score, seconds))
        {
            Some(score) => {
                let prompt = format!("{}{plan}\n<abc>\n", song.later_chat(true));
                self.start(state, Step::Score, &prompt)?;
                state.ids = self.text.encode(score)?;
            }
            None => {
                let prompt = format!("{}{plan}\n\n", song.later_chat(false));
                self.start(state, Step::Music, &prompt)?;
            }
        }
        state.plan = Some(plan);
        Ok(())
    }

    /// Write the score. Returns whether it was paused.
    fn score(&self, song: &Song, state: &mut State, listener: &mut dyn Listener) -> Result<bool> {
        let ended = self.sample(
            Pass {
                stage: &self.score,
                sampling: song.sampling().score(),
                mark: Some(SCORE_END),
                seed: song.seed,
                limit: SCORE_LIMIT,
            },
            state,
            listener,
            None,
        )?;
        if ended == Ended::Paused {
            return Ok(true);
        }
        let plan = state.plan.clone().context("The plan is missing")?;
        let mut written = self.text.decode(&state.ids)?;
        if ended == Ended::Mark {
            if let Some(start) = written.find(SCORE_END) {
                written.truncate(start + SCORE_END.len());
            }
        }
        if ended != Ended::Mark || !written.ends_with(SCORE_END) {
            let Some(complete) = score::complete_bars(&written) else {
                listener.event(Event::Warning("The score has no complete bar".into()))?;
                state.score = None;
                let prompt = format!("{}{plan}\n\n", song.later_chat(false));
                self.start(state, Step::Music, &prompt)?;
                return Ok(false);
            };
            let warning = "The score was not closed; complete bars were kept";
            listener.event(Event::Warning(warning.into()))?;
            listener.event(Event::Score(complete))?;
            written = format!("{complete}\n{SCORE_END}");
        }
        let score = written.strip_suffix(SCORE_END).unwrap_or(&written);
        state.score = Some(score.to_owned());
        let chat = song.later_chat(song.compose);
        let prompt = format!("{chat}{plan}\n<abc>\n{written}\n\n");
        self.start(state, Step::Music, &prompt)?;
        Ok(false)
    }

    /// Write the music. Returns whether it was paused.
    fn music(&self, song: &Song, state: &mut State, listener: &mut dyn Listener) -> Result<bool> {
        let seconds = song.given.duration.unwrap_or_else(|| song.longest());
        let limit = (seconds * TOKENS_PER_SECOND).floor() as usize;
        ensure!(limit >= 2, "The song is too short");
        let sampling = song.sampling().music();
        let mut guard = RepeatGuard::new(&sampling, state.ids.len());
        let seed = song.seed.wrapping_add(1 + state.recoveries);
        let ended = self.sample(
            Pass {
                stage: &self.music,
                sampling,
                mark: None,
                seed,
                limit,
            },
            state,
            listener,
            Some(&mut guard),
        )?;
        if !guard.tripped() {
            let held = guard.flush();
            listener.event(Event::Music {
                codes: &self.text.codes(&held),
                limit,
            })?;
        }
        if guard.tripped() {
            let count = guard.rewind(&mut state.ids);
            state.music.truncate(self.text.codes(&state.ids).len());
            if listener.cancelled() {
                return Ok(true);
            }
            let message = format!(
                "The language model wrote the same token {count} times in a row after {} music tokens",
                state.ids.len()
            );
            if state.recoveries >= STUCK_RECOVERIES {
                bail!("{message}, {} times in this song", state.recoveries + 1);
            }
            state.recoveries += 1;
            listener.event(Event::Warning(format!(
                "{message}; the music goes on from before that run"
            )))?;
            return Ok(false);
        }
        if ended == Ended::Paused {
            return Ok(true);
        }
        ensure!(
            !state.music.is_empty(),
            "The language model emitted no music tokens"
        );
        state.complete = true;
        Ok(false)
    }
}

/// What a finished pass over the plan left behind.
enum Read {
    Closed(String, Plan),
    /// The plan up to a given field it missed, for the model to continue from.
    Corrected(String),
    Broken(anyhow::Error),
}
