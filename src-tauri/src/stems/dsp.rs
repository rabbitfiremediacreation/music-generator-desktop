use super::mix::{ChannelFx, Mix, Track};
pub(super) mod detune;
pub(super) mod dynamic_eq;
pub(crate) mod dynamics;
pub(super) mod returns;
pub(super) use crate::signal::biquad::amplitude;
use crate::signal::biquad::{eq, Band, Biquad, IDENTITY};
use dynamic_eq::{DynamicBand, DynamicEqSettings, Response};
use dynamics::Dynamics;

fn filter(value: f64, rate: f64) -> [f64; 5] {
    let amount = (value.abs() - 3.0) / 97.0;
    if amount <= 0.0 {
        return IDENTITY;
    }
    let (band, start, end) = if value < 0.0 {
        (Band::LowPass, 20_000_f64.min(rate * 0.45), 80.0)
    } else {
        (Band::HighPass, 20.0, 5_000_f64.min(rate * 0.45))
    };
    let frequency = start * (end / start).powf(amount);
    let [b0, b1, b2, a1, a2] = eq(band, frequency, 0.0, rate);
    let wet = ((value.abs() - 3.0) / 8.0).min(1.0);
    [
        1.0 + (b0 - 1.0) * wet,
        a1 + (b1 - a1) * wet,
        a2 + (b2 - a2) * wet,
        a1,
        a2,
    ]
}

/// Processing order mirrors the realtime strip, with immutable export controls.
pub(super) struct Strip {
    filters: [Biquad; 4],
    dynamic_eq: Vec<DynamicBand>,
    de_esser: Option<DynamicBand>,
    dynamics: Dynamics,
    width: f64,
    left: f64,
    right: f64,
}

impl Strip {
    pub(super) fn new(track: &Track, rate: f64) -> Self {
        let gain = if track.gain_off {
            0.0
        } else {
            amplitude(f64::from(track.gain_db))
        };
        Self::with_settings(
            track.fx,
            &track.dynamic_eq,
            gain,
            f64::from(track.pan),
            rate,
        )
    }

    fn with_settings(
        fx: ChannelFx,
        dynamic_eq: &DynamicEqSettings,
        gain: f64,
        pan: f64,
        rate: f64,
    ) -> Self {
        let ChannelFx {
            low_db,
            mid_db,
            high_db,
            comp,
            limit,
            width,
            filter: cutoff,
            de_ess,
            dynamics,
        } = fx;
        Self {
            filters: [
                filter(cutoff, rate),
                eq(Band::Low, 100.0, low_db, rate),
                eq(Band::Mid, 1000.0, mid_db, rate),
                eq(Band::High, 10_000.0, high_db, rate),
            ]
            .map(Biquad::new),
            dynamic_eq: dynamic_eq
                .bands
                .iter()
                .filter(|_| !dynamic_eq.bypass)
                .map(|band| DynamicBand::new(band.band, Response::eq(band.q), rate))
                .collect(),
            de_esser: DynamicBand::de_esser(de_ess, rate),
            dynamics: Dynamics::new(comp, limit, dynamics, rate),
            width: width / 100.0,
            left: gain * (1.0 - pan.max(0.0)),
            right: gain * (1.0 + pan.min(0.0)),
        }
    }

    pub(super) fn process(&mut self, pair: &mut [f64; 2], fade: f64) {
        for band in &mut self.filters {
            band.process(pair);
        }
        for band in &mut self.dynamic_eq {
            band.process(pair, 1.0);
        }
        if let Some(de_esser) = &mut self.de_esser {
            de_esser.process(pair, 1.0);
        }
        self.dynamics.compress(pair);
        if self.width != 1.0 {
            let mid = (pair[0] + pair[1]) / 2.0;
            let side = (pair[0] - pair[1]) * self.width / 2.0;
            *pair = [mid + side, mid - side];
        }
        pair[0] *= self.left * fade;
        pair[1] *= self.right * fade;
        self.dynamics.limit(pair);
    }
}

pub(super) struct Master {
    dynamics: Dynamics,
    gain: f64,
}

impl Master {
    pub(super) fn new(mix: &Mix, rate: f64) -> Self {
        let gain = if mix.master_off {
            0.0
        } else {
            amplitude(f64::from(mix.master_db))
        };
        Self {
            dynamics: Dynamics::new(mix.master_comp, mix.master_limit, mix.master_dynamics, rate),
            gain,
        }
    }

    pub(super) fn process(&mut self, pair: &mut [f64; 2]) {
        self.dynamics.compress(pair);
        pair[0] *= self.gain;
        pair[1] *= self.gain;
        self.dynamics.limit(pair);
    }
}
