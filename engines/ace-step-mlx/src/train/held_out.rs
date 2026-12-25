//! Measures how well the adapter fits recordings it does not learn from. A falling loss means that
//! it learns the style, a rising one that it learns its own recordings by heart.

use super::{
    draw::{spread_times, Draw, Recording},
    lesson::Teacher,
};
use anyhow::{ensure, Result};
use mlx_rs::{transforms::async_eval, Array};
use training_kit::events::{Code, Failure};

/// Steps between two measurements for each draw of one. A draw takes about a third of the time of
/// a step, so measuring takes about a twentieth of the time of the training.
const STEPS_PER_DRAW: usize = 8;
/// More draws of one recording tell little more.
const MOST_PER_RECORDING: usize = 6;

/// The same draws for every measurement, so that all values can be compared, also after a
/// training was continued.
pub struct HeldOut {
    draws: Vec<Draw>,
}

/// Which of `count` recordings each draw belongs to, if a measurement comes every `steps` steps.
/// Each chosen one gets equally many, spread over all draws. Of too many, some are chosen evenly.
fn plan(count: usize, steps: usize) -> Vec<usize> {
    let most = (steps / STEPS_PER_DRAW).max(1);
    let chosen = count.min(most);
    let each = (most / chosen.max(1)).min(MOST_PER_RECORDING);
    let round = (0..chosen).map(|index| index * count / chosen);
    round.cycle().take(chosen * each).collect()
}

impl HeldOut {
    /// Prepare the measurements for a training that has one every `steps` steps.
    pub fn new(recordings: &[Recording], steps: u32) -> Result<Self> {
        let plan = plan(recordings.len(), steps as usize);
        let times = spread_times(plan.len());
        let draws = (0..)
            .zip(plan)
            .zip(times)
            .map(|((number, index), time)| Draw::measuring(&recordings[index], number, time));
        Ok(Self {
            draws: draws.collect::<Result<_>>()?,
        })
    }

    /// The mean loss with `tensors`, if there is anything to measure.
    pub fn loss(&self, teacher: &mut Teacher, tensors: &[Array]) -> Result<Option<f32>> {
        if self.draws.is_empty() {
            return Ok(None);
        }
        let mut sum = Array::from_f32(0.0);
        for draw in &self.draws {
            sum += teacher.loss(tensors, draw)?;
            async_eval([&sum])?;
        }
        let loss = sum.item_exact::<f32>() / self.draws.len() as f32;
        ensure!(loss.is_finite(), Failure::from(Code::TrainingDiverged));
        Ok(Some(loss))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_measurement_stays_small_and_treats_recordings_alike() {
        assert!(plan(0, 250).is_empty());
        assert_eq!(plan(1, 250), [0; MOST_PER_RECORDING]);
        assert_eq!(plan(3, 120), [0, 1, 2].repeat(5));
        assert_eq!(plan(12, 40), [0, 2, 4, 7, 9]);
        assert_eq!(plan(12, 1), [0]);
    }
}
