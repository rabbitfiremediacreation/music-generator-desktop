//! Peak level in short windows, to tell single peaks from dense passages.
use super::{
    super::true_peak::{TruePeak, DELAY},
    decibels, quantile,
};

const WINDOW_SECONDS: f64 = 0.01;

pub(super) struct Peaks {
    meter: TruePeak,
    window: usize,
    filled: usize,
    current: f64,
    windows: Vec<f64>,
}

impl Peaks {
    pub fn new(rate: f64) -> Self {
        Self {
            meter: TruePeak::new(),
            window: (rate * WINDOW_SECONDS) as usize,
            filled: 0,
            current: 0.0,
            windows: Vec::new(),
        }
    }

    pub fn add(&mut self, pair: [f64; 2]) {
        self.current = self.current.max(self.meter.add(pair));
        self.filled += 1;
        if self.filled == self.window {
            self.windows.push(std::mem::take(&mut self.current));
            self.filled = 0;
        }
    }

    /// The usual and the highest peak, including the last frames that are still on their way.
    pub fn finish(mut self) -> (f64, f64) {
        for _ in 0..DELAY {
            self.add([0.0; 2]);
        }
        self.windows.push(self.current);
        [0.99, 1.0]
            .map(|share| quantile(&mut self.windows, share).unwrap_or_default())
            .map(|peak| decibels(peak * peak))
            .into()
    }
}
