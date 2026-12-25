//! The training loop.

use super::{
    adapter as saved,
    draw::{self, Draw, Recording},
    held_out::HeldOut,
    lesson::Teacher,
    optimizer::Optimizer,
};
use crate::{
    base::Model,
    model::{adapter, Decoder},
};
use anyhow::{ensure, Result};
use mlx_rs::{transforms::async_eval, Array};
use std::rc::Rc;
use training_kit::{
    checkpoints::Checkpoints,
    events::{Code, Event, Failure, Phase},
    request::Options,
    stop,
};

/// Everything a step changes and what it needs for that.
pub struct Trainer {
    model: &'static Model,
    teacher: Teacher,
    recordings: Vec<Recording>,
    held_out: HeldOut,
    tensors: Vec<Array>,
    optimizer: Optimizer,
    options: Options,
}

/// A step the GPU is computing.
struct Running {
    loss: Array,
    /// Length of the gradients.
    length: Array,
}

impl Running {
    /// Wait for the step and return its loss. Damaged numbers end the training before they are
    /// saved.
    fn finish(self) -> Result<f32> {
        let (loss, length) = (
            self.loss.item_exact::<f32>(),
            self.length.item_exact::<f32>(),
        );
        ensure!(
            loss.is_finite() && length.is_finite(),
            Failure::from(Code::TrainingDiverged)
        );
        Ok(loss)
    }
}

impl Trainer {
    pub fn new(
        model: &'static Model,
        decoder: Decoder,
        recordings: Vec<Recording>,
        held_out: &[Recording],
        options: Options,
    ) -> Result<Self> {
        let tensors = adapter::start(&decoder.shapes(), options.rank as i32, options.seed.into())?;
        let factor = options.alpha as f32 / options.rank as f32;
        Ok(Self {
            model,
            teacher: Teacher::new(Rc::new(decoder), factor),
            recordings,
            held_out: HeldOut::new(held_out, options.checkpoint_every)?,
            optimizer: Optimizer::new(&tensors, options.learning_rate, options.steps)?,
            tensors,
            options,
        })
    }

    /// Go on from the newest saved step, if there is one.
    pub fn restore(&mut self, checkpoints: &Checkpoints) -> Result<()> {
        if let Some(newest) = checkpoints.latest() {
            self.tensors = saved::load(&newest.weights, self.tensors.len())?;
            self.optimizer.restore(&newest.optimizer, newest.step)?;
        }
        Ok(())
    }

    fn save(&self, checkpoints: &Checkpoints) -> Result<()> {
        checkpoints.save(
            self.optimizer.taken,
            &saved::config(self.model, self.options.rank, self.options.alpha),
            |file| saved::save(&self.tensors, file),
            |file| self.optimizer.save(file),
        )
    }

    /// Report how well the current state fits the recordings that are not trained.
    fn measure(&mut self) -> Result<()> {
        if let Some(loss) = self.held_out.loss(&mut self.teacher, &self.tensors)? {
            let step = self.optimizer.taken;
            Event::HeldOut { step, loss }.print();
        }
        Ok(())
    }

    fn pairs(&self) -> usize {
        self.tensors.len() / 2
    }

    /// The loss of one draw and its gradients, as this draw's share of a batch.
    fn learn(&mut self, number: u64) -> Result<(Array, Vec<Array>)> {
        let song = draw::song(number, self.recordings.len(), self.options.seed);
        let draw = Draw::new(
            &self.recordings[song],
            number,
            self.options.seed,
            self.pairs(),
        )?;
        let (loss, gradients) = self.teacher.gradients(&self.tensors, &draw)?;
        if self.options.batch_size == 1 {
            return Ok((loss, gradients));
        }
        let share = Array::from_f32(1.0 / self.options.batch_size as f32);
        let gradients = gradients.iter().map(|gradient| gradient * &share);
        Ok((loss * &share, gradients.collect()))
    }

    /// Let the GPU start the next step. It depends only on the seed, its number and the state,
    /// so a continued training repeats it. A batch averages the gradients of single songs.
    fn advance(&mut self) -> Result<Running> {
        let batch = u64::from(self.options.batch_size);
        let first = u64::from(self.optimizer.taken) * batch;
        let (mut loss, mut gradients) = self.learn(first)?;
        for number in first + 1..first + batch {
            async_eval(gradients.iter().chain([&loss]))?;
            let (other, others) = self.learn(number)?;
            loss += other;
            let pairs = gradients.iter().zip(&others);
            gradients = pairs.map(|(sum, other)| sum + other).collect();
        }
        let length = self.optimizer.step(&mut self.tensors, gradients)?;
        let state = self.tensors.iter().chain(self.optimizer.arrays());
        async_eval(state.chain([&loss, &length]))?;
        Ok(Running { loss, length })
    }

    fn is_time_to_save(&self) -> bool {
        let taken = self.optimizer.taken;
        taken.is_multiple_of(self.options.checkpoint_every)
            || taken == self.options.steps
            || stop::requested()
    }

    /// Train up to the last step, saving regularly and before a stop. The GPU already gets the
    /// next step while the current one is still running, unless that one is to be saved. The first
    /// and every saved state is measured. After a stop, the continued training does that at its
    /// beginning. Returns whether the training got to the end.
    pub fn run(&mut self, checkpoints: &Checkpoints) -> Result<bool> {
        let steps = self.options.steps;
        let progress = |completed: u32, loss| {
            Event::progress(Phase::Train, completed as usize, steps as usize, loss);
        };
        let mut completed = self.optimizer.taken;
        progress(completed, None);
        self.measure()?;
        let mut following = None;
        while completed < steps {
            let running = match following.take() {
                Some(running) => running,
                None if stop::requested() => return Ok(false),
                None => self.advance()?,
            };
            let save = self.is_time_to_save();
            if !save {
                following = Some(self.advance()?);
            }
            let loss = running.finish()?;
            completed += 1;
            progress(completed, Some(loss));
            if save {
                self.save(checkpoints)?;
                if !stop::requested() {
                    self.measure()?;
                }
            }
        }
        Ok(true)
    }
}
