use crate::mastering::oversample::{sinc_taps, DELAY, TAPS};
use std::sync::LazyLock;

const PHASES: usize = 64;
const SEARCH_STRIDE: usize = 4;

/// Filters for the points between two frames. The last one is the first of the next frame.
static FILTERS: LazyLock<Vec<[f64; TAPS]>> = LazyLock::new(|| {
    (0..=PHASES)
        .map(|phase| {
            let fraction = phase as f64 / PHASES as f64;
            sinc_taps(|tap| tap as f64 - (DELAY - 1) as f64 - fraction)
        })
        .collect()
});

/// A stretch of the source. Everything outside of it is silent.
pub(crate) struct Window {
    pub(crate) first: i64,
    pub(crate) frames: Vec<[f64; 2]>,
}

impl Window {
    fn at(&self, frame: i64) -> [f64; 2] {
        usize::try_from(frame - self.first)
            .ok()
            .and_then(|index| self.frames.get(index))
            .copied()
            .unwrap_or_default()
    }

    /// The source at a position between its frames.
    fn between(&self, position: f64) -> [f64; 2] {
        let frame = position.floor();
        let point = (position - frame) * PHASES as f64;
        let phase = point.floor();
        let fraction = point - phase;
        let filters = &FILTERS[phase as usize..];
        let start = frame as i64 - (DELAY as i64 - 1);
        let mut sum = [0.0; 2];
        for (index, (current, next)) in filters[0].iter().zip(&filters[1]).enumerate() {
            let weight = current + (next - current) * fraction;
            let [left, right] = self.at(start + index as i64);
            sum[0] += left * weight;
            sum[1] += right * weight;
        }
        sum
    }

    /// How much the source differs from itself `lag` frames away.
    fn difference(&self, start: i64, lag: i64, span: usize, stride: usize) -> f64 {
        (start..start + span as i64)
            .step_by(stride)
            .map(|frame| {
                let (here, there) = (self.at(frame), self.at(frame + lag));
                (here[0] - there[0]).powi(2) + (here[1] - there[1]).powi(2)
            })
            .sum()
    }
}

/// Shifts the pitch by reading the source slightly faster or slower. Before the reading point is
/// 12 ms off, it fades to the most similar place on the other side, so the timing holds without a
/// delay. The export counterpart of frontend/react/stems/dsp-detune.ts.
pub(crate) struct Detune {
    span: usize,
    drift: f64,
    offset: f64,
    fading_offset: f64,
    fade: usize,
}

impl Detune {
    /// Zero cents need no processing at all.
    pub(crate) fn new(cents: f64, rate: f64) -> Option<Self> {
        (cents != 0.0).then(|| Self {
            span: (rate * 0.012).round() as usize,
            drift: (cents / 1200.0).exp2() - 1.0,
            offset: 0.0,
            fading_offset: 0.0,
            fade: 0,
        })
    }

    /// Frames that the source must provide before and after the processed ones.
    pub(crate) fn margin(&self) -> usize {
        2 * self.span + TAPS
    }

    pub(crate) fn process(&mut self, source: &Window, frame: u64) -> [f64; 2] {
        let frame = frame as f64;
        if self.fade == 0 && self.offset.abs() >= self.span as f64 {
            self.fading_offset = self.offset;
            self.offset += self.similar_lag(source, (frame + self.offset).floor() as i64) as f64;
            self.fade = self.span;
        }
        let mut pair = source.between(frame + self.offset);
        if self.fade > 0 {
            let fading = self.fade as f64 / self.span as f64;
            let old = source.between(frame + self.fading_offset);
            pair = std::array::from_fn(|side| pair[side] * (1.0 - fading) + old[side] * fading);
            self.fade -= 1;
        }
        self.offset += self.drift;
        self.fading_offset += self.drift;
        pair
    }

    /// The jump back over the center after which the source continues most like it does here.
    fn similar_lag(&self, source: &Window, start: i64) -> i64 {
        let direction = -self.offset.signum() as i64;
        let closest = |first: usize, last: usize, stride: usize| {
            let mut best = (first, f64::INFINITY);
            for lag in (first..=last).step_by(stride) {
                let difference =
                    source.difference(start, direction * lag as i64, self.span, stride);
                if difference < best.1 {
                    best = (lag, difference);
                }
            }
            best.0
        };
        let (nearest, farthest) = (self.span, 2 * self.span);
        let rough = closest(nearest, farthest, SEARCH_STRIDE);
        let first = nearest.max(rough - SEARCH_STRIDE);
        direction * closest(first, farthest.min(rough + SEARCH_STRIDE), 1) as i64
    }
}
