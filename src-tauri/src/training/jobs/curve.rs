//! The curve of the loss, small enough to store and to draw.

/// The loss of a single step jumps around, so the curve holds averages of neighbouring steps.
pub(super) struct Curve {
    width: u32,
    sum: f64,
    count: u32,
    end: u32,
}

impl Curve {
    const POINTS: u32 = 200;

    pub(super) fn new(steps: u32) -> Self {
        Self {
            width: steps.div_ceil(Self::POINTS).max(1),
            sum: 0.0,
            count: 0,
            end: 0,
        }
    }

    /// Take the loss of a step. Gives a point once all steps that belong to it are there.
    pub(super) fn add(&mut self, step: u32, loss: f64) -> Option<(u32, f64)> {
        if self.count == 0 {
            self.end = step.div_ceil(self.width) * self.width;
        }
        self.sum += loss;
        self.count += 1;
        if step < self.end {
            return None;
        }
        let point = (self.end, self.sum / f64::from(self.count));
        (self.sum, self.count) = (0.0, 0);
        Some(point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbouring_steps_share_a_point() {
        let mut curve = Curve::new(600);
        let points: Vec<_> = (1..=7).filter_map(|step| curve.add(step, 1.0)).collect();
        assert_eq!(points, [(3, 1.0), (6, 1.0)]);
        assert_eq!(curve.add(8, 4.0), None);
        assert_eq!(curve.add(9, 1.0), Some((9, 2.0)));
    }

    #[test]
    fn a_short_training_keeps_every_step() {
        let mut curve = Curve::new(3);
        let points: Vec<_> = (1..=3).filter_map(|step| curve.add(step, 0.5)).collect();
        assert_eq!(points, [(1, 0.5), (2, 0.5), (3, 0.5)]);
    }
}
