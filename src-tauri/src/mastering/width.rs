//! Changes to the side signal only, so the mono sum always stays as it was.
use super::{audio::Block, chain::Stage, profile::Profile};
use crate::signal::biquad::{eq, Band, Biquad};

/// Below this frequency the side signal fades back to its original level.
const BASS_HZ: f64 = 250.0;
const MONO_HZ: f64 = 120.0;
/// Even the widest passages keep more mid than side.
const WIDEST: f64 = -1.0;

/// Filters the side signal alone.
pub(super) struct Side(pub Biquad);

impl Stage for Side {
    fn process(&mut self, block: &mut Block) {
        for pair in block {
            let mid = (pair[0] + pair[1]) / 2.0;
            let mut side = [(pair[0] - pair[1]) / 2.0, 0.0];
            self.0.process(&mut side);
            *pair = [mid + side[0], mid - side[0]];
        }
    }
}

/// Widen everything above the bass.
pub(super) struct Width;

impl Width {
    pub fn gain(gain_db: f64, profile: &Profile) -> f64 {
        gain_db.min(WIDEST - profile.widest).max(0.0)
    }

    /// Widen by up to `gain_db`, as far as the widest passages leave room for it.
    pub fn stage(gain_db: f64, profile: &Profile, rate: f64) -> Option<Box<dyn Stage>> {
        let gain = Self::gain(gain_db, profile);
        let widen = eq(Band::High, BASS_HZ, gain, rate);
        (gain > 0.0).then(|| Box::new(Side(Biquad::new(widen))) as Box<dyn Stage>)
    }
}

/// Remove the side signal of the lowest notes.
pub(super) fn mono_bass(rate: f64) -> Box<dyn Stage> {
    Box::new(Side(Biquad::new(eq(Band::HighPass, MONO_HZ, 0.0, rate))))
}
