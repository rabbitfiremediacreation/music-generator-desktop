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
pub const DROPOUT: f32 = 0.1;

/// All pairs in the order layer, attention, projection.
#[derive(Clone, Copy)]
pub struct Adapter<'a> {
    tensors: &'a [Array],
    /// Alpha divided by the rank.
    factor: f32,
    /// Random keys of all pairs, `[pairs, 2]`. Without them nothing is left out.
    keys: Option<&'a Array>,
    /// Number of the first pair.
    first: usize,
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

    /// The pairs of one attention.
    pub fn group(&self, layer: usize, attention: usize) -> Self {
        let first = GROUP * (ATTENTIONS.len() * layer + attention);
        Self {
            tensors: &self.tensors[2 * first..2 * (first + GROUP)],
            factor: self.factor,
            keys: self.keys,
            first,
        }
    }

    /// What pair `index` adds to the output of its projection.
    pub fn branch(&self, index: usize, x: &Array) -> Result<Array> {
        let precision = x.dtype();
        let [down, up] = [0, 1].map(|side| self.tensors[2 * index + side].as_dtype(precision));
        let x = match self.keys {
            Some(keys) => &drop_out(x, &keys.index((self.first + index) as i32))?,
            None => x,
        };
        let factor = Array::from_f32(self.factor).as_dtype(precision)?;
        x.matmul(down?.t())?.matmul(up?.t())?.multiply(factor)
    }
}

/// Leave numbers out at random and enlarge the others, so that the sum stays the same on average.
fn drop_out(x: &Array, key: &Array) -> Result<Array> {
    let kept = random::bernoulli(&Array::from_f32(1.0 - DROPOUT), x.shape(), key)?;
    let enlarged = x * Array::from_f32(1.0 / (1.0 - DROPOUT)).as_dtype(x.dtype())?;
    ops::select(&kept, &enlarged, &Array::from_f32(0.0).as_dtype(x.dtype())?)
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
        let first = all.group(3, 1).tensors[4].item_exact::<i32>();
        assert_eq!(first, 2 * (GROUP as i32 * 7 + 2));
    }
}
