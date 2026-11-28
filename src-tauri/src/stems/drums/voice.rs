use super::{model::PadSettings, sample::Sample};

const CHOKE_SECONDS: f64 = 0.005;
const VELOCITY_RANGE_DB: f32 = 24.0;
const HOLD_SHARE: f64 = 0.3;

/// One triggered sample with pitch, decay, level and pan resolved for the project rate.
pub(super) struct Voice<'a> {
    sample: &'a Sample,
    step: f64,
    length: f64,
    hold: f64,
    gains: [f32; 2],
    choke: Option<(u64, u64)>,
}

impl<'a> Voice<'a> {
    pub(super) fn new(sample: &'a Sample, pad: &PadSettings, velocity: f32, rate: u32) -> Self {
        let step = f64::from(sample.rate) / f64::from(rate) * 2f64.powf(f64::from(pad.tune) / 12.0);
        let length = sample.frames.len() as f64 / step * f64::from(pad.decay);
        let level = db(pad.gain_db + pad.velocity * VELOCITY_RANGE_DB * (velocity - 1.0));
        let angle = (f64::from(pad.pan) + 1.0) * std::f64::consts::FRAC_PI_4;
        Self {
            sample,
            step,
            length,
            hold: if pad.decay < 1.0 {
                length * HOLD_SHARE
            } else {
                length
            },
            gains: [level * angle.cos() as f32, level * angle.sin() as f32]
                .map(|gain| gain * std::f32::consts::SQRT_2),
            choke: None,
        }
    }

    /// Fade out quickly from `frame` (relative to the voice start), like a closing hi-hat.
    pub(super) fn choke_at(&mut self, frame: u64, rate: u32) {
        self.choke = Some((frame, (CHOKE_SECONDS * f64::from(rate)).ceil() as u64));
    }

    pub(super) fn frames(&self) -> u64 {
        let natural = self.length.round() as u64;
        self.choke
            .map_or(natural, |(start, fade)| natural.min(start + fade))
    }

    /// Mix the voice into `output`, whose first frame is `offset` frames after the voice start.
    pub(super) fn add_to(&self, output: &mut [[f32; 2]], offset: u64) {
        let end = self.frames();
        for (index, frame) in output.iter_mut().enumerate() {
            let position = offset + index as u64;
            if position >= end {
                break;
            }
            let [left, right] = self.read(position as f64 * self.step);
            let gain = self.envelope(position);
            frame[0] += left * self.gains[0] * gain;
            frame[1] += right * self.gains[1] * gain;
        }
    }

    fn read(&self, position: f64) -> [f32; 2] {
        let index = position as usize;
        let fraction = (position - index as f64) as f32;
        let frames = &self.sample.frames;
        let current = frames.get(index).copied().unwrap_or([0.0; 2]);
        let next = frames.get(index + 1).copied().unwrap_or([0.0; 2]);
        [0, 1].map(|side| current[side] + (next[side] - current[side]) * fraction)
    }

    fn envelope(&self, position: u64) -> f32 {
        let time = position as f64;
        let decay = if time <= self.hold {
            1.0
        } else {
            let share = ((time - self.hold) / (self.length - self.hold).max(1.0)).min(1.0);
            0.5 + 0.5 * (std::f64::consts::PI * share).cos()
        };
        let choke = self.choke.map_or(1.0, |(start, fade)| {
            1.0 - (position.saturating_sub(start) as f64 / fade as f64).min(1.0)
        });
        (decay * choke) as f32
    }
}

fn db(value: f32) -> f32 {
    10f32.powf(value / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stems::drums::model::SampleRef;

    fn sample(rate: u32, frames: usize) -> Sample {
        Sample {
            rate,
            frames: vec![[1.0, 1.0]; frames],
        }
    }

    fn pad() -> PadSettings {
        PadSettings::new(SampleRef::Builtin("tr808-fischer/ch".into()))
    }

    fn render(voice: &Voice, frames: usize) -> Vec<[f32; 2]> {
        let mut output = vec![[0.0; 2]; frames];
        voice.add_to(&mut output, 0);
        output
    }

    #[test]
    fn neutral_pad_plays_unity_center() {
        let source = sample(44_100, 4);
        let output = render(&Voice::new(&source, &pad(), 1.0, 44_100), 6);
        assert!((output[0][0] - 1.0).abs() < 1e-6 && (output[0][1] - 1.0).abs() < 1e-6);
        assert_eq!(output[5], [0.0, 0.0]);
    }

    #[test]
    fn tuning_up_an_octave_halves_the_length() {
        let source = sample(44_100, 100);
        let mut settings = pad();
        settings.tune = 12.0;
        assert_eq!(Voice::new(&source, &settings, 1.0, 44_100).frames(), 50);
    }

    #[test]
    fn source_rate_is_converted() {
        let source = sample(22_050, 100);
        assert_eq!(Voice::new(&source, &pad(), 1.0, 44_100).frames(), 200);
    }

    #[test]
    fn velocity_scales_by_the_pad_amount() {
        let source = sample(44_100, 4);
        let mut settings = pad();
        let soft = render(&Voice::new(&source, &settings, 0.5, 44_100), 1)[0][0];
        assert!((soft - db(-12.0)).abs() < 1e-4);
        settings.velocity = 0.0;
        let flat = render(&Voice::new(&source, &settings, 0.5, 44_100), 1)[0][0];
        assert!((flat - 1.0).abs() < 1e-6);
    }

    #[test]
    fn hard_pan_keeps_power_on_one_side() {
        let source = sample(44_100, 4);
        let mut settings = pad();
        settings.pan = -1.0;
        let [left, right] = render(&Voice::new(&source, &settings, 1.0, 44_100), 1)[0];
        assert!((left - std::f32::consts::SQRT_2).abs() < 1e-5 && right.abs() < 1e-6);
    }

    #[test]
    fn short_decay_fades_to_silence() {
        let source = sample(44_100, 1000);
        let mut settings = pad();
        settings.decay = 0.1;
        let voice = Voice::new(&source, &settings, 1.0, 44_100);
        let output = render(&voice, 120);
        assert_eq!(voice.frames(), 100);
        assert!(output[10][0] > 0.99 && output[99][0] < 0.01 && output[110][0] == 0.0);
    }

    #[test]
    fn choke_ends_the_voice_early() {
        let source = sample(44_100, 10_000);
        let mut voice = Voice::new(&source, &pad(), 1.0, 44_100);
        voice.choke_at(100, 44_100);
        assert_eq!(voice.frames(), 100 + 221);
        let output = render(&voice, 400);
        assert!(output[99][0] > 0.99 && output[320][0] < 0.01 && output[330][0] == 0.0);
    }

    #[test]
    fn rendering_can_start_mid_voice() {
        let source = Sample {
            rate: 44_100,
            frames: (0..10).map(|i| [i as f32; 2]).collect(),
        };
        let mut output = vec![[0.0; 2]; 2];
        Voice::new(&source, &pad(), 1.0, 44_100).add_to(&mut output, 5);
        assert!((output[0][0] - 5.0).abs() < 1e-5);
    }
}
