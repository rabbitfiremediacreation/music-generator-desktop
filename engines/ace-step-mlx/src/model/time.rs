//! What the decoder learns about the time of the diffusion.

use super::weights::{Projection, Weights};
use anyhow::Result;
use mlx_rs::{error, nn, ops, Array};

const HALF_WIDTH: i32 = 128;
const LONGEST_PERIOD: f32 = 10_000.0;
const SCALE: f32 = 1000.0;

/// One of the two time embeddings.
struct Embedding {
    first: Projection,
    second: Projection,
    modulation: Projection,
}

/// Cosines and sines of `time`, a tensor of shape `[1]`.
fn waves(time: &Array) -> error::Result<Array> {
    let steps = ops::arange::<_, f32>(0, HALF_WIDTH, None)?;
    let rates = (steps * Array::from_f32(-LONGEST_PERIOD.ln() / HALF_WIDTH as f32)).exp()?;
    let angles = time * Array::from_f32(SCALE) * rates;
    ops::concatenate(&[angles.cos()?, angles.sin()?], -1)?.reshape(&[1, 2 * HALF_WIDTH])
}

impl Embedding {
    fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        let mut load = |part: &str| Projection::load(weights, &format!("{name}.{part}"));
        Ok(Self {
            first: load("linear_1")?,
            second: load("linear_2")?,
            modulation: load("time_proj")?,
        })
    }

    fn forward(&self, time: &Array) -> error::Result<(Array, Array)> {
        let hidden = nn::silu(self.first.forward(&waves(time)?)?)?;
        let hidden = self.second.forward(&hidden)?;
        let modulation = self.modulation.forward(&nn::silu(&hidden)?)?;
        Ok((hidden, modulation))
    }
}

/// The embedding of the time and the one of its distance to a second time. That distance is
/// always zero for this model, so its embedding is a constant.
pub struct Clock {
    time: Embedding,
    still: (Array, Array),
}

/// The time as the output layer (`[1, 1, width]`) and the layers (`[1, 6, width]`) read it.
pub struct Moment {
    pub output: Array,
    pub layers: Array,
}

impl Clock {
    pub fn load(weights: &mut Weights) -> Result<Self> {
        let distance = Embedding::load(weights, "decoder.time_embed_r")?;
        Ok(Self {
            time: Embedding::load(weights, "decoder.time_embed")?,
            still: distance.forward(&Array::from_slice(&[0.0f32], &[1]))?,
        })
    }

    pub fn read(&self, time: &Array) -> error::Result<Moment> {
        let (output, layers) = self.time.forward(time)?;
        Ok(Moment {
            output: (output + &self.still.0).reshape(&[1, 1, -1])?,
            layers: (layers + &self.still.1).reshape(&[1, 6, -1])?,
        })
    }

    /// The constants to compute once and keep.
    pub fn arrays(&self) -> [&Array; 2] {
        [&self.still.0, &self.still.1]
    }
}
