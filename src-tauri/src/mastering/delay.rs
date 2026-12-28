//! Stereo frames that wait, and their mean while they do.
use std::collections::VecDeque;

pub(super) type Pair = [f64; 2];

pub(super) struct Delay(VecDeque<Pair>);

impl Delay {
    pub fn new(frames: usize) -> Self {
        Self(VecDeque::from(vec![[0.0; 2]; frames]))
    }

    pub fn frames(&self) -> usize {
        self.0.len()
    }

    pub fn process(&mut self, pair: Pair) -> Pair {
        self.0.push_back(pair);
        self.0.pop_front().unwrap_or_default()
    }
}

/// Mean of the last frames.
pub(super) struct Average {
    frames: Delay,
    sum: Pair,
}

impl Average {
    pub fn new(length: usize) -> Self {
        Self {
            frames: Delay::new(length),
            sum: [0.0; 2],
        }
    }

    pub fn process(&mut self, pair: Pair) -> Pair {
        let oldest = self.frames.process(pair);
        self.sum = [0, 1].map(|side| self.sum[side] + pair[side] - oldest[side]);
        self.sum.map(|sum| sum / self.frames.frames() as f64)
    }
}
