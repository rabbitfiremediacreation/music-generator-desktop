//! Changes to the side signal only, so the mono sum always stays as it was.
use super::{audio::Block, chain::Stage, profile::Profile};
use crate::signal::biquad::{eq, Band, Biquad};

/// Below this frequency the side signal fades back to its original level.
const BASS_HZ: f64 = 250.0;
const MONO_HZ: f64 = 120.0;
/// Even the widest passages keep more mid than side.
const WIDEST: f64 = -1.0;

fn process_side(filter: &mut Biquad, block: &mut Block) {
    for pair in block {
        let mid = (pair[0] + pair[1]) / 2.0;
        let mut side = [(pair[0] - pair[1]) / 2.0, 0.0];
        filter.process(&mut side);
        *pair = [mid + side[0], mid - side[0]];
    }
}

/// Widen everything above the bass.
pub(super) struct Width(Biquad);

impl Width {
    /// Widen by up to `gain_db`, as far as the widest passages leave room for it.
    pub fn stage(gain_db: f64, profile: &Profile, rate: f64) -> Option<Box<dyn Stage>> {
        let gain = gain_db.min(WIDEST - profile.widest);
        (gain > 0.0).then(|| Box::new(Self::new(gain, rate)) as Box<dyn Stage>)
    }

    fn new(gain_db: f64, rate: f64) -> Self {
        Self(Biquad::new(eq(Band::High, BASS_HZ, gain_db, rate)))
    }
}

impl Stage for Width {
    fn process(&mut self, block: &mut Block) {
        process_side(&mut self.0, block);
    }
}

/// Remove the side signal of the lowest notes.
pub(super) struct MonoBass(Biquad);

impl MonoBass {
    pub fn new(rate: f64) -> Self {
        Self(Biquad::new(eq(Band::HighPass, MONO_HZ, 0.0, rate)))
    }
}

impl Stage for MonoBass {
    fn process(&mut self, block: &mut Block) {
        process_side(&mut self.0, block);
    }
}
