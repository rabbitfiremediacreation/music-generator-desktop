//! How a token is chosen: the published defaults of each stage and the official decoder's rules.
//!
//! `truncate`, `penalize` and `accept` follow `acemusic/backend/mlx/sampled_round.py` and
//! `mlx_dspark` operation for operation, because the same seed gives the same tokens only if the
//! probabilities are the same numbers.

use anyhow::{ensure, Result};
use mlx_rs::{
    ops,
    ops::indexing::{take_along_axis, topk_axis, IndexOp},
    random::{self, RandomState},
    Array, Dtype,
};
use serde::{Deserialize, Serialize};

/// `penalty` applies once per occurrence among the last `window` tokens of the stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sampling {
    pub temperature: f64,
    pub top_k: i32,
    pub top_p: f64,
    pub penalty: f64,
    pub window: usize,
}

pub const PLAN: Sampling = Sampling {
    temperature: 1.0,
    top_k: 30,
    top_p: 0.9,
    penalty: 1.0,
    window: 0,
};
pub const SCORE: Sampling = Sampling {
    temperature: 0.7,
    top_k: 30,
    top_p: 0.9,
    penalty: 1.005,
    window: 100,
};
pub const MUSIC: Sampling = Sampling {
    temperature: 1.0,
    top_k: 100,
    top_p: 0.95,
    penalty: 1.2,
    window: 50,
};

/// The values of one stage that a song sets itself.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Changes {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_k: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    window: Option<usize>,
}

impl Changes {
    fn over(self, defaults: Sampling) -> Sampling {
        Sampling {
            temperature: self.temperature.unwrap_or(defaults.temperature),
            top_k: self.top_k.unwrap_or(defaults.top_k),
            top_p: self.top_p.unwrap_or(defaults.top_p),
            penalty: self.penalty.unwrap_or(defaults.penalty),
            window: self.window.unwrap_or(defaults.window),
        }
    }
}

/// How a song samples its stages; what it leaves open keeps the published defaults.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Stages {
    plan: Changes,
    abc: Changes,
    music: Changes,
}

impl Stages {
    pub fn plan(&self) -> Sampling {
        self.plan.over(PLAN)
    }

    pub fn score(&self) -> Sampling {
        self.abc.over(SCORE)
    }

    pub fn music(&self) -> Sampling {
        self.music.over(MUSIC)
    }

    pub fn validate(&self) -> Result<()> {
        [self.plan(), self.score(), self.music()]
            .iter()
            .try_for_each(Sampling::validate)
    }
}

impl Sampling {
    /// The limits of the official service.
    fn validate(&self) -> Result<()> {
        for (name, value, low, high) in [
            ("temperature", self.temperature, 0.05, 2.0),
            ("top_k", f64::from(self.top_k), 1.0, 1000.0),
            ("top_p", self.top_p, 0.01, 1.0),
            ("penalty", self.penalty, 1.0, 2.0),
            ("window", self.window as f64, 0.0, 100.0),
        ] {
            ensure!(
                (low..=high).contains(&value),
                "sampling {name} must be between {low} and {high}"
            );
        }
        Ok(())
    }

    pub fn penalizes(&self) -> bool {
        self.penalty != 1.0 && self.window > 0
    }

    /// Probabilities of scores at this temperature, cut to the likely tokens.
    pub fn likely(&self, scores: &Array) -> Result<Array> {
        let scaled = scores * like(1.0 / self.temperature, scores)?;
        truncate(
            &ops::softmax_axis(&scaled, -1, None)?,
            self.top_p,
            self.top_k,
        )
    }

    /// The same for scores that are divided by the temperature, as the accept test does.
    pub fn target(&self, scores: &Array) -> Result<Array> {
        let scaled = scores / like(self.temperature, scores)?;
        truncate(
            &ops::softmax_axis(&scaled, -1, None)?,
            self.top_p,
            self.top_k,
        )
    }
}

/// A scalar the way Python combines it with an array: in the array's own precision.
fn like(value: f64, array: &Array) -> Result<Array> {
    Ok(Array::from_f32(value as f32).as_dtype(array.dtype())?)
}

const GROUPS: i32 = 256;
const SHORT_ROW: i32 = 8192;

/// The `count` largest values of each row in any order, found in groups instead of one long sort.
fn largest(probabilities: &Array, count: i32) -> Result<Array> {
    let size = probabilities.dim(-1);
    let mut groups = if size > SHORT_ROW { GROUPS } else { 1 };
    while groups > 1 && ((size + groups - 1) / groups < 2 * count || 4 * groups * count > size) {
        groups /= 2;
    }
    if groups < 2 {
        let sorted = ops::sort_axis(probabilities, -1)?;
        return Ok(sorted.index((.., size - count..)));
    }
    let width = (size + groups - 1) / groups;
    let rows = probabilities.dim(0);
    let padded = ops::pad(
        probabilities,
        &[(0, 0), (0, width * groups - size)],
        None,
        None,
    )?;
    let candidates = topk_axis(padded.reshape(&[rows, groups, width])?, count, -1)?;
    Ok(topk_axis(
        candidates.reshape(&[rows, groups * count])?,
        count,
        -1,
    )?)
}

/// Keep exactly `top_k` tokens, renormalize, then keep the most likely ones up to `top_p`.
///
/// Rows are `[rows, vocabulary]` and stay normalized. Of tokens tied with the last value
/// taken, the ones with the lowest ids fill the remaining places.
pub fn truncate(probabilities: &Array, top_p: f64, top_k: i32) -> Result<Array> {
    let size = probabilities.dim(-1);
    let limited = 0 < top_k && top_k < size;
    if top_p >= 1.0 && !limited {
        return Ok(probabilities.clone());
    }
    let top = match limited {
        true => largest(probabilities, top_k)?,
        false => probabilities.clone(),
    };
    let ordered = -ops::sort_axis(-top, -1)?;
    let inside = if top_p < 1.0 {
        let before = ordered.cumsum(-1, None, None)? - &ordered;
        before.lt(like(top_p, &ordered)? * ordered.sum_axis(-1, true)?)?
    } else {
        ops::ones::<bool>(ordered.shape())?
    };
    let infinity = like(f64::INFINITY, &ordered)?;
    let zero = like(0.0, &ordered)?;
    let taken = inside.sum_axis(-1, true)?;
    let cutoff = ops::select(&inside, &ordered, &infinity)?.min_axis(-1, true)?;
    let budget = taken - ordered.gt(&cutoff)?.sum_axis(-1, true)?;
    let mass = ops::select(&inside, &ordered, &zero)?.sum_axis(-1, true)?;
    let tied = probabilities.eq(&cutoff)?;
    let rank = tied.as_dtype(Dtype::Float32)?.cumsum(-1, None, None)?;
    let keep = probabilities
        .gt(&cutoff)?
        .logical_or(tied.logical_and(rank.le(budget)?)?)?;
    let floor = like(1e-12, &mass)?;
    Ok(ops::select(&keep, probabilities, &zero)? / ops::maximum(mass, floor)?)
}

/// Move repeated tokens away from being chosen again.
///
/// Row i of `scores` follows `history` and the first `first + i` tokens of `draft`; both hold
/// positions of the last axis. Among the last `window` of those, every occurrence of a token
/// scales its score by `penalty`: a negative score is multiplied, any other divided.
pub fn penalize(
    scores: &Array,
    history: &[u32],
    draft: Option<&Array>,
    sampling: &Sampling,
    first: i32,
) -> Result<Array> {
    let rows = scores.dim(0);
    let drafted = first + rows - 1;
    let known = history.len() as i32;
    let mut tokens = Array::from_slice(history, &[known]).as_dtype(Dtype::Int32)?;
    if let Some(draft) = draft.filter(|_| drafted > 0) {
        let draft = draft.index(..drafted).as_dtype(Dtype::Int32)?;
        tokens = ops::concatenate(&[tokens, draft], 0)?;
    }
    let count = tokens.dim(0);
    if count == 0 || !sampling.penalizes() {
        return Ok(scores.clone());
    }
    let position = Array::arange::<_, i32>(None, count, None)?.reshape(&[1, count])?;
    let end = (Array::arange::<_, i32>(None, rows, None)? + Array::from_int(known + first))
        .reshape(&[rows, 1])?;
    let window = Array::from_int(sampling.window as i32);
    let visible = position
        .lt(&end)?
        .logical_and(position.ge(&end - window)?)?
        .as_dtype(Dtype::Float32)?;
    let same = tokens
        .reshape(&[count, 1])?
        .eq(tokens.reshape(&[1, count])?)?
        .as_dtype(Dtype::Float32)?;
    let occurrences = visible.matmul(same)?;
    let multiplier = Array::from_f32(sampling.penalty as f32).power(occurrences)?;
    let index = ops::broadcast_to(tokens.reshape(&[1, count])?, &[rows, count])?;
    let scores = scores.as_dtype(Dtype::Float32)?;
    let values = take_along_axis(&scores, &index, -1)?;
    let negative = values.lt(Array::from_f32(0.0))?;
    let scaled = ops::select(&negative, &values * &multiplier, &values / &multiplier)?;
    Ok(scores.put_along_axis(&index, &scaled, -1)?)
}

/// The random numbers of one sampling call, drawn in the official runtime's order.
pub struct Random(RandomState);

impl Random {
    pub fn new(seed: u64) -> Result<Self> {
        Ok(Self(RandomState::with_seed(seed)?))
    }

    /// A position in `probabilities`, a vector `[vocabulary]` as in the official runtime. MLX
    /// draws another position from the same values as `[1, vocabulary]`, so that is an error.
    pub fn choose(&mut self, probabilities: &Array) -> Result<Array> {
        ensure!(
            probabilities.ndim() == 1,
            "a token is drawn from a vector, not from the shape {:?}",
            probabilities.shape()
        );
        let floor = like(1e-20, probabilities)?;
        let scores = (probabilities + floor).log()?;
        let key = self.0.next_key()?;
        Ok(random::categorical(&scores, -1, None, &key)?)
    }

    /// How many drafted tokens the target accepts, and the token after them.
    ///
    /// `target` are the target's probabilities after the anchor and after each drafted token,
    /// `proposed` the probabilities the draft was sampled from. A drafted token is accepted
    /// with probability min(1, p / q); the first rejected one is drawn again from what the
    /// target wants beyond the proposal. Both results are lazy scalars.
    pub fn accept(
        &mut self,
        target: &Array,
        draft: &Array,
        proposed: &Array,
    ) -> Result<(Array, Array)> {
        let length = draft.dim(0);
        let column = draft.reshape(&[length, 1])?;
        let wanted = take_along_axis(target.index(..length), &column, -1)?.reshape(&[length])?;
        let offered = take_along_axis(proposed.index(..length), &column, -1)?.reshape(&[length])?;
        let key = self.0.next_key()?;
        let chance = random::uniform::<_, f32>(0.0, 1.0, &[length], &key)?;
        let ratio = wanted / ops::maximum(&offered, like(1e-9, &offered)?)?;
        let accepted = chance.lt(ops::minimum(Array::from_f32(1.0), ratio)?)?;
        let count = accepted
            .as_dtype(Dtype::Int32)?
            .cumprod(None, None, None)?
            .sum(None)?;
        let after = target.take_axis(&count, 0)?;
        let last = ops::minimum(&count, Array::from_int(length - 1))?;
        let beyond = ops::maximum(
            after.clone() - proposed.take_axis(&last, 0)?,
            like(0.0, &after)?,
        )?;
        let total = beyond.sum(None)?;
        let floor = like(1e-9, &total)?;
        let beyond = &beyond / ops::maximum(total, floor)?;
        let rejected = count.lt(Array::from_int(length))?;
        let next = self.choose(&ops::select(&rejected, &beyond, &after)?)?;
        Ok((count, next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(values: &[f32]) -> Array {
        Array::from_slice(values, &[1, values.len() as i32])
    }

    #[test]
    fn a_song_changes_single_values_within_the_official_limits() {
        let stages = |json: &str| serde_json::from_str::<Stages>(json).unwrap();
        let untouched = stages("{}");
        assert_eq!(
            (untouched.plan(), untouched.score(), untouched.music()),
            (PLAN, SCORE, MUSIC)
        );
        let changed = stages(r#"{"abc": {"temperature": 0.5, "window": 0}}"#);
        let expected = Sampling {
            temperature: 0.5,
            window: 0,
            ..SCORE
        };
        assert_eq!((changed.score(), changed.music()), (expected, MUSIC));
        assert!(changed.validate().is_ok());
        for outside in [
            r#"{"plan": {"temperature": 0.04}}"#,
            r#"{"abc": {"top_k": 0}}"#,
            r#"{"music": {"top_p": 1.01}}"#,
            r#"{"music": {"penalty": 0.9}}"#,
            r#"{"music": {"window": 101}}"#,
        ] {
            assert!(stages(outside).validate().is_err(), "{outside}");
        }
    }

    #[test]
    fn truncation_keeps_exactly_top_k_and_breaks_ties_by_id() {
        let probabilities = row(&[0.1, 0.3, 0.3, 0.2, 0.1]);
        let kept = truncate(&probabilities, 1.0, 2).unwrap();
        assert_eq!(kept.as_slice::<f32>(), [0.0, 0.5, 0.5, 0.0, 0.0]);
        let kept = truncate(&probabilities, 1.0, 4).unwrap();
        let expected = [0.1 / 0.9, 0.3 / 0.9, 0.3 / 0.9, 0.2 / 0.9, 0.0];
        for (actual, expected) in kept.as_slice::<f32>().iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn the_nucleus_includes_the_token_that_crosses_top_p() {
        let kept = truncate(&row(&[0.5, 0.3, 0.15, 0.05]), 0.7, 0).unwrap();
        let expected = [0.5 / 0.8, 0.3 / 0.8, 0.0, 0.0];
        for (actual, expected) in kept.as_slice::<f32>().iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn the_largest_values_of_a_long_row_come_from_its_groups() {
        let size = 3 * SHORT_ROW;
        let mut values = vec![0.0_f32; size as usize];
        for (rank, position) in [5, 9000, 20_000, 24_000].into_iter().enumerate() {
            values[position] = 4.0 - rank as f32;
        }
        let top = largest(&Array::from_slice(&values, &[1, size]), 3).unwrap();
        let mut top = top.as_slice::<f32>().to_vec();
        top.sort_by(f32::total_cmp);
        assert_eq!(top, [2.0, 3.0, 4.0]);
    }

    #[test]
    fn the_penalty_counts_every_occurrence_inside_the_window() {
        let sampling = Sampling {
            penalty: 2.0,
            window: 3,
            ..MUSIC
        };
        let scores = Array::from_slice(&[8.0_f32, -1.0, 4.0, 8.0, -1.0, 4.0], &[2, 3]);
        let draft = Array::from_slice(&[2_u32], &[1]);
        let penalized = penalize(&scores, &[2, 0, 0, 1], Some(&draft), &sampling, 0).unwrap();
        assert_eq!(
            penalized.as_slice::<f32>(),
            [2.0, -2.0, 4.0, 4.0, -2.0, 2.0]
        );
    }

    #[test]
    fn a_token_is_only_drawn_from_a_vector() {
        let probabilities = row(&[0.0, 1.0, 0.0]);
        let mut random = Random::new(7).unwrap();
        assert!(random.choose(&probabilities).is_err());
        let position = random.choose(&probabilities.index(0)).unwrap();
        assert_eq!(position.item_exact::<u32>(), 1);
    }

    #[test]
    fn a_proposal_the_target_rules_out_is_replaced() {
        let target = Array::from_slice(&[0.0_f32, 1.0, 0.0, 1.0, 0.0, 0.0], &[2, 3]);
        let proposed = Array::from_slice(&[1.0_f32, 0.0, 0.0], &[1, 3]);
        let draft = Array::from_slice(&[0_u32], &[1]);
        let (count, next) = Random::new(7)
            .unwrap()
            .accept(&target, &draft, &proposed)
            .unwrap();
        assert_eq!(
            (count.item_exact::<i32>(), next.item_exact::<u32>()),
            (0, 1)
        );
    }

    #[test]
    fn a_proposal_the_target_shares_is_kept_and_followed() {
        let target = Array::from_slice(&[1.0_f32, 0.0, 0.0, 0.0, 0.0, 1.0], &[2, 3]);
        let proposed = Array::from_slice(&[1.0_f32, 0.0, 0.0], &[1, 3]);
        let draft = Array::from_slice(&[0_u32], &[1]);
        let (count, next) = Random::new(7)
            .unwrap()
            .accept(&target, &draft, &proposed)
            .unwrap();
        assert_eq!(
            (count.item_exact::<i32>(), next.item_exact::<u32>()),
            (1, 2)
        );
    }
}
