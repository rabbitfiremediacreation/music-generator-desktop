//! Second-order filter sections shared by the stem mixer and mastering.

pub(crate) const IDENTITY: [f64; 5] = [1.0, 0.0, 0.0, 0.0, 0.0];

pub(crate) fn amplitude(db: f64) -> f64 {
    10_f64.powf(db / 20.0)
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Band {
    LowPass,
    HighPass,
    Low,
    Mid,
    High,
}

pub(crate) fn eq(band: Band, frequency: f64, gain: f64, rate: f64) -> [f64; 5] {
    let pass = matches!(band, Band::LowPass | Band::HighPass);
    if !pass && gain == 0.0 {
        return IDENTITY;
    }
    let angle = std::f64::consts::TAU * frequency.min(rate * 0.45) / rate;
    let (s, c) = angle.sin_cos();
    let a = 10_f64.powf(gain / 40.0);
    let q = if band == Band::Mid {
        0.7
    } else {
        std::f64::consts::FRAC_1_SQRT_2
    };
    let alpha = s / (2.0 * q);
    let norm = |b0, b1, b2, a0, a1, a2| [b0 / a0, b1 / a0, b2 / a0, a1 / a0, a2 / a0];
    if pass {
        let b = if band == Band::LowPass {
            (1.0 - c) / 2.0
        } else {
            (1.0 + c) / 2.0
        };
        let sign = if band == Band::LowPass { 2.0 } else { -2.0 };
        return norm(b, sign * b, b, 1.0 + alpha, -2.0 * c, 1.0 - alpha);
    }
    if band == Band::Mid {
        return norm(
            1.0 + alpha * a,
            -2.0 * c,
            1.0 - alpha * a,
            1.0 + alpha / a,
            -2.0 * c,
            1.0 - alpha / a,
        );
    }
    let plus = a + 1.0;
    let minus = a - 1.0;
    let slope = 2.0 * a.sqrt() * alpha;
    if band == Band::Low {
        return norm(
            a * (plus - minus * c + slope),
            2.0 * a * (minus - plus * c),
            a * (plus - minus * c - slope),
            plus + minus * c + slope,
            -2.0 * (minus + plus * c),
            plus + minus * c - slope,
        );
    }
    norm(
        a * (plus + minus * c + slope),
        -2.0 * a * (minus + plus * c),
        a * (plus + minus * c - slope),
        plus - minus * c + slope,
        2.0 * (minus - plus * c),
        plus - minus * c - slope,
    )
}

pub(crate) struct Biquad {
    coefficients: [f64; 5],
    delays: [[f64; 2]; 2],
    bypass: bool,
}

impl Biquad {
    pub(crate) fn band_pass(frequency: f64, q: f64, rate: f64) -> Self {
        let (sin, cos) = (std::f64::consts::TAU * frequency / rate).sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self::new([
            alpha / a0,
            0.0,
            -alpha / a0,
            -2.0 * cos / a0,
            (1.0 - alpha) / a0,
        ])
    }

    /// Keeps every level and turns the phase exactly like two `Band::LowPass` filters in a row.
    pub(crate) fn all_pass(frequency: f64, rate: f64) -> Self {
        let (sin, cos) = (std::f64::consts::TAU * frequency / rate).sin_cos();
        let alpha = sin * std::f64::consts::FRAC_1_SQRT_2;
        let a0 = 1.0 + alpha;
        let (a1, a2) = (-2.0 * cos / a0, (1.0 - alpha) / a0);
        Self::new([a2, a1, 1.0, a1, a2])
    }

    pub(crate) fn new(coefficients: [f64; 5]) -> Self {
        Self {
            coefficients,
            delays: [[0.0; 2]; 2],
            bypass: coefficients == IDENTITY,
        }
    }

    pub(crate) fn process(&mut self, pair: &mut [f64; 2]) {
        if self.bypass {
            return;
        }
        let [b0, b1, b2, a1, a2] = self.coefficients;
        for (sample, [z1, z2]) in pair.iter_mut().zip(&mut self.delays) {
            let input = *sample;
            let output = input * b0 + *z1;
            *z1 = input * b1 - output * a1 + *z2;
            *z2 = input * b2 - output * a2;
            *sample = output;
        }
    }
}
