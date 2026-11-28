use super::{
    detect::detect,
    model::{Detection, Pad},
};

const RATE: u32 = 44_100;

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }
}

/// Mix a synthetic voice in with a short fade-out so its end adds no click.
fn add(signal: &mut [f32], at: usize, voice: impl Iterator<Item = f32>) {
    let voice: Vec<f32> = voice.collect();
    let fade = 2000.min(voice.len());
    let length = voice.len();
    for (index, (sample, value)) in signal[at..].iter_mut().zip(voice).enumerate() {
        *sample += value * ((length - index) as f32 / fade as f32).min(1.0);
    }
}

fn kick(level: f32) -> impl Iterator<Item = f32> {
    (0..RATE as usize / 3).map(move |i| {
        let t = i as f32 / RATE as f32;
        let phase = std::f32::consts::TAU * (50.0 * t + 4.0 * (1.0 - (-t * 30.0).exp()));
        level * phase.sin() * (-t * 9.0).exp()
    })
}

/// Snare wires are noise through a one-pole low-pass; `brightness` 1.0 leaves them white.
fn snare(level: f32, seed: u32, brightness: f32) -> impl Iterator<Item = f32> {
    let mut noise = Noise(seed);
    let mut wires = 0.0;
    (0..RATE as usize / 5).map(move |i| {
        let t = i as f32 / RATE as f32;
        wires = brightness * noise.next() + (1.0 - brightness) * wires;
        level
            * (2.0 * wires * (-t * 25.0).exp()
                + 0.5 * (std::f32::consts::TAU * 190.0 * t).sin() * (-t * 30.0).exp())
    })
}

/// An 808-style boom: a pitch-dropping sine that sustains for `seconds`.
fn boom(level: f32, seconds: f32) -> impl Iterator<Item = f32> {
    (0..(seconds * RATE as f32) as usize).map(move |i| {
        let t = i as f32 / RATE as f32;
        let phase = std::f32::consts::TAU * (50.0 * t + 4.0 * (1.0 - (-t * 30.0).exp()));
        level * phase.sin() * (-t * 0.5).exp()
    })
}

fn hat(level: f32, decay: f32, seed: u32) -> impl Iterator<Item = f32> {
    soft_hat(level, decay, 0.0, seed)
}

/// High-passed noise that fades in over `attack` seconds, as separated stems often smear hats.
fn soft_hat(level: f32, decay: f32, attack: f32, seed: u32) -> impl Iterator<Item = f32> {
    let mut noise = Noise(seed);
    let mut previous = 0.0;
    (0..RATE as usize / 2).map(move |i| {
        let t = i as f32 / RATE as f32;
        let white = noise.next();
        let high = white - previous;
        previous = white;
        let fade_in = if attack > 0.0 {
            (t / attack).min(1.0)
        } else {
            1.0
        };
        level * high * fade_in * (-t * decay).exp()
    })
}

/// A steady high-passed noise bed like the hiss a separated stem keeps between hits.
fn hiss(level: f32, frames: usize) -> impl Iterator<Item = f32> {
    let mut noise = Noise(99);
    let mut previous = 0.0;
    (0..frames).map(move |_| {
        let white = noise.next();
        let high = white - previous;
        previous = white;
        level * high
    })
}

fn at(seconds: f32) -> usize {
    (seconds * RATE as f32) as usize
}

fn pattern() -> (Vec<f32>, Vec<(Pad, usize)>) {
    let mut signal = vec![0.0; at(4.0)];
    let mut expected = Vec::new();
    for beat in 0..6 {
        let time = 0.25 + beat as f32 * 0.5;
        let pad = if beat % 2 == 0 { Pad::Kick } else { Pad::Snare };
        match pad {
            Pad::Kick => add(&mut signal, at(time), kick(0.8)),
            _ => add(&mut signal, at(time), snare(0.5, beat, 0.35)),
        }
        expected.push((pad, at(time)));
        let off = time + 0.25;
        let open = beat == 3;
        add(
            &mut signal,
            at(off),
            hat(0.3, if open { 6.0 } else { 70.0 }, 100 + beat),
        );
        expected.push((if open { Pad::OpenHat } else { Pad::ClosedHat }, at(off)));
    }
    expected.sort_by_key(|&(pad, frame)| (frame, pad));
    (signal, expected)
}

#[test]
fn synthetic_groove_is_transcribed() {
    let (signal, expected) = pattern();
    let hits = detect(&signal, RATE, &Detection::default());
    let found: Vec<_> = hits.iter().map(|hit| (hit.pad, hit.frame)).collect();
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for ((pad, frame), (expected_pad, expected_frame)) in found.iter().zip(&expected) {
        assert_eq!(pad, expected_pad, "{found:?}");
        assert!(
            frame.abs_diff(*expected_frame as u64) <= 88,
            "{frame} vs {expected_frame}"
        );
    }
}

#[test]
fn louder_hits_get_higher_velocity() {
    let mut signal = vec![0.0; at(2.0)];
    add(&mut signal, at(0.2), kick(0.9));
    add(&mut signal, at(1.0), kick(0.3));
    let hits = detect(&signal, RATE, &Detection::default());
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!(hits[0].velocity > hits[1].velocity + 0.2);
    assert!(hits[0].velocity > 0.9);
}

#[test]
fn sensitivity_controls_faint_hits() {
    let mut signal = vec![0.0; at(2.0)];
    add(&mut signal, at(0.2), kick(0.9));
    add(&mut signal, at(1.0), kick(0.02));
    let mut detection = Detection {
        sensitivity: [0.0; 4],
    };
    assert_eq!(detect(&signal, RATE, &detection).len(), 1);
    detection.sensitivity[Pad::Kick.index()] = 100.0;
    assert_eq!(detect(&signal, RATE, &detection).len(), 2);
}

fn transcribe(signal: &[f32]) -> Vec<(Pad, usize)> {
    let hits = detect(signal, RATE, &Detection::default());
    hits.iter()
        .map(|hit| (hit.pad, (hit.frame as usize + 441) / 882 * 882))
        .collect()
}

#[test]
fn snares_over_a_sustained_bass_stay_snares() {
    let mut signal = vec![0.0; at(3.0)];
    add(&mut signal, at(0.1), boom(0.9, 2.9));
    add(&mut signal, at(1.0), snare(0.1, 1, 0.35));
    add(&mut signal, at(2.0), snare(0.1, 2, 0.35));
    assert_eq!(
        transcribe(&signal),
        [
            (Pad::Kick, at(0.1)),
            (Pad::Snare, at(1.0)),
            (Pad::Snare, at(2.0))
        ]
    );
}

#[test]
fn bright_snares_are_not_hats() {
    let mut signal = vec![0.0; at(2.5)];
    for (index, time) in [0.5, 1.5].into_iter().enumerate() {
        add(&mut signal, at(time), snare(0.5, index as u32, 1.0));
        add(
            &mut signal,
            at(time + 0.5),
            hat(0.3, 70.0, 10 + index as u32),
        );
    }
    let pads: Vec<Pad> = transcribe(&signal)
        .into_iter()
        .map(|(pad, _)| pad)
        .collect();
    assert_eq!(
        pads,
        [Pad::Snare, Pad::ClosedHat, Pad::Snare, Pad::ClosedHat]
    );
}

#[test]
fn hats_with_a_smeared_attack_are_found() {
    let mut signal = vec![0.0; at(1.5)];
    add(&mut signal, 0, hiss(0.03, at(1.5)));
    for (index, time) in [0.2, 0.5, 0.8, 1.1].into_iter().enumerate() {
        add(
            &mut signal,
            at(time),
            soft_hat(0.3, 30.0, 0.03, index as u32),
        );
    }
    let hits = transcribe(&signal);
    assert_eq!(hits.len(), 4, "{hits:?}");
    assert!(
        hits.iter()
            .all(|&(pad, _)| matches!(pad, Pad::ClosedHat | Pad::OpenHat)),
        "{hits:?}"
    );
}

#[test]
fn rumble_far_below_the_loud_kicks_is_ignored_by_default() {
    let mut signal = vec![0.0; at(2.0)];
    add(&mut signal, at(0.2), kick(0.9));
    add(&mut signal, at(1.0), kick(0.03));
    assert_eq!(transcribe(&signal), [(Pad::Kick, at(0.2))]);
}

#[test]
fn silence_has_no_hits() {
    assert!(detect(&vec![0.0; at(1.0)], RATE, &Detection::default()).is_empty());
}
