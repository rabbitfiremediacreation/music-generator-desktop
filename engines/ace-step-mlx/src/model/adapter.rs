//! The matrices a training changes: one LoRA pair beside each projection of all attentions.

use mlx_rs::{error::Result, ops, ops::indexing::IndexOp, random, Array, Dtype};

pub const LAYERS: usize = 24;
pub const ATTENTIONS: [&str; 2] = ["self_attn", "cross_attn"];
pub const PROJECTIONS: [&str; 4] = ["q_proj", "k_proj", "v_proj", "o_proj"];
/// Pairs of one attention.
const GROUP: usize = PROJECTIONS.len();
pub const PAIRS: usize = LAYERS * ATTENTIONS.len() * GROUP;
/// `down` and `up` of every pair.
pub const TENSORS: usize = 2 * PAIRS;

/// Chance of an input number to be left out by a pair while it learns.
pub const DROPOUT: f64 = 0.1;

/// All pairs in the order layer, attention, projection.
#[derive(Clone, Copy)]
pub struct Adapter<'a> {
    pub(super) tensors: &'a [Array],
    /// Alpha divided by the rank.
    pub(super) factor: f32,
    /// Random keys of all pairs, `[pairs, 2]`. Without them nothing is left out.
    pub(super) keys: Option<&'a Array>,
    /// Number of the first pair.
    pub(super) first: usize,
}

impl<'a> Adapter<'a> {
    pub fn new(tensors: &'a [Array], factor: f32, keys: Option<&'a Array>) -> Self {
        Self {
            tensors,
            factor,
            keys,
            first: 0,
        }
    }

    /// Part `index` of these pairs, cut into parts of `size` pairs.
    fn part(&self, index: usize, size: usize) -> Self {
        let start = index * size;
        Self {
            tensors: &self.tensors[2 * start..2 * (start + size)],
            first: self.first + start,
            ..*self
        }
    }

    /// Of all pairs, those of one layer.
    pub fn layer(&self, index: usize) -> Self {
        self.part(index, ATTENTIONS.len() * GROUP)
    }

    /// Of the pairs of a layer, those of one attention.
    pub fn attention(&self, index: usize) -> Self {
        self.part(index, GROUP)
    }

    /// What pair `index` adds to the output of its projection.
    pub fn branch(&self, index: usize, x: &Array) -> Result<Array> {
        let [down, up] = [0, 1].map(|side| &self.tensors[2 * index + side]);
        let x = match self.keys {
            Some(keys) => &drop_out(x, &keys.index((self.first + index) as i32))?,
            None => x,
        };
        let change = x.matmul(down.t())?.matmul(up.t())?;
        change.multiply(Array::from_f32(self.factor))
    }
}

/// Leave numbers out at random and enlarge the others, so that the sum stays the same on average.
fn drop_out(x: &Array, key: &Array) -> Result<Array> {
    let share = 1.0 - DROPOUT as f32;
    let kept = random::bernoulli(&Array::from_f32(share), x.shape(), key)?;
    let enlarged = x * Array::from_f32(1.0 / share);
    ops::select(&kept, &enlarged, Array::from_f32(0.0))
}

/// Names of all projections with a pair, like `layers.0.self_attn.q_proj`.
pub fn names() -> impl Iterator<Item = String> {
    (0..LAYERS).flat_map(|layer| {
        ATTENTIONS.into_iter().flat_map(move |attention| {
            PROJECTIONS.map(|projection| format!("layers.{layer}.{attention}.{projection}"))
        })
    })
}

/// Fresh pairs as PEFT starts them: `down` random, `up` zero. `shapes` holds the outputs and
/// inputs of every projection.
pub fn start(shapes: &[[i32; 2]], rank: i32, seed: u64) -> Result<Vec<Array>> {
    let mut tensors = Vec::with_capacity(2 * shapes.len());
    let mut state = random::RandomState::with_seed(seed)?;
    for [outputs, inputs] in shapes {
        let bound = (*inputs as f32).powf(-0.5);
        let key = state.next_key()?;
        tensors.push(random::uniform::<_, f32>(
            -bound,
            bound,
            &[rank, *inputs],
            &key,
        )?);
        tensors.push(ops::zeros_dtype(&[*outputs, rank], Dtype::Float32)?);
    }
    Ok(tensors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_tensors_have_the_same_order() {
        let names: Vec<String> = names().collect();
        assert_eq!(2 * names.len(), TENSORS);
        assert_eq!(names[GROUP * (2 * 3 + 1) + 2], "layers.3.cross_attn.v_proj");
        let tensors: Vec<Array> = (0..TENSORS as i32).map(Array::from_int).collect();
        let all = Adapter::new(&tensors, 1.0, None);
        let first = all.layer(3).attention(1).tensors[4].item_exact::<i32>();
        assert_eq!(first, 2 * (GROUP as i32 * 7 + 2));
    }
}
