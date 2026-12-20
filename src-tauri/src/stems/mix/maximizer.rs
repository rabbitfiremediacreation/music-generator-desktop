//! The maximizer behind the master fader.
use crate::{
    mastering::{chain::Chain, maximizer::CEILING_DB, Maximizer},
    signal::biquad::amplitude,
};
use serde::{Deserialize, Serialize};

const MOST_GAIN: f64 = 12.0;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct MaximizerSettings {
    pub mode: Maximizer,
    pub gain_db: f64,
}

impl MaximizerSettings {
    pub(super) fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub(super) fn valid(&self) -> bool {
        (0.0..=MOST_GAIN).contains(&self.gain_db)
    }

    pub(super) fn active(&self) -> bool {
        self.mode != Maximizer::Off
    }

    /// The stages that raise the mix to the ceiling, or none that change it.
    pub(super) fn chain(&self, rate: f64) -> Chain {
        Chain::new(if self.active() {
            self.mode
                .stages(amplitude(self.gain_db), amplitude(CEILING_DB), rate)
        } else {
            Vec::new()
        })
    }
}
