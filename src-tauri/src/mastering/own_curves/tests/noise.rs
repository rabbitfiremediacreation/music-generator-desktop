//! Quiet and unusual recordings, whose noise or loudest instrument must not pass for highs.
use super::{signals::*, *};

/// `samples` as a 32 kHz file of 16 bits that is converted back to the full rate. `gain` is the
/// level at which it is stored.
fn upsampled(samples: &[f64], gain: f64) -> Vec<f64> {
    let mut seed = 5;
    let half_step = 0.5 / (32_767.0 * gain);
    let stored: Vec<f64> = samples
        .iter()
        .map(|sample| sample + half_step * (noise(&mut seed) + noise(&mut seed)))
        .collect();
    cut(&stored, 16_000.0, SLOPED)
}

/// Presence and air that the file at `path` asks of `song`. A file of noise alone has no curve.
fn asked(song: &Profile, path: &Path) -> [f64; 2] {
    match curve(path, &work()) {
        Ok(levels) => highs(song, levels, Preset::Balanced),
        Err(error) => {
            assert_eq!(error.to_string(), "master_curve_silent");
            [0.0; 2]
        }
    }
}

#[test]
fn the_noise_of_16_bits_has_no_clearance() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("noise.wav");
    store(&path, &vec![0.0; 4 * RATE as usize], 1.0, Storage::Dithered);
    let clearance = measure(&path, &work()).unwrap().even.clearance;
    for (center, level) in clearance.bands().filter(|(center, _)| *center > 1_000.0) {
        let level = level.unwrap();
        assert!(level.abs() < 1.0, "{center} Hz: {level} dB");
    }
}

/// A bass or keys hold hardly any highs, so what a file has there is its noise, once or twice.
#[test]
fn noise_never_asks_for_highs() {
    let folder = tempfile::tempdir().unwrap();
    let song = dark(folder.path());
    let path = folder.path().join("reference.wav");
    for dull in [0.97, 0.99] {
        let instrument = darkened(&white(), dull);
        for gain in [1.0, 0.3, 0.1, 0.06, 0.03, 0.01, 0.004] {
            let again = upsampled(&instrument, gain);
            for (kind, samples) in [("once", &instrument), ("upsampled", &again)] {
                for storage in [Storage::Pcm16, Storage::Dithered] {
                    store(&path, samples, gain, storage);
                    let gains = asked(&song, &path);
                    let case = format!("{dull} {gain} {kind} {storage:?}");
                    assert!(gains.iter().all(|gain| *gain <= 0.0), "{case}: {gains:?}");
                }
            }
        }
    }
}

#[test]
fn a_quiet_tone_above_the_cutoff_does_not_move_the_end() {
    let folder = tempfile::tempdir().unwrap();
    let song = dark(folder.path());
    let path = folder.path().join("reference.wav");
    let short = cut(&pink(&white()), 16_400.0, SHARP);
    for tone in [0.0, 0.0003, 0.001, 0.003] {
        store(
            &path,
            &with_tone(&short, 17_500.0, tone),
            0.3,
            Storage::Dithered,
        );
        assert_eq!(asked(&song, &path), [0.0; 2], "{tone}");
    }
}

#[test]
fn a_loud_instrument_that_ends_steeply_is_not_the_end_of_the_song() {
    let folder = tempfile::tempdir().unwrap();
    let song = dark(folder.path());
    let path = folder.path().join("reference.wav");
    for end in [740, 1_500, 5_000] {
        let loud = (60..=end)
            .step_by(20)
            .fold(pink(&white()), |mixed, frequency| {
                with_tone(&mixed, f64::from(frequency), 0.05)
            });
        store(&path, &loud, 0.1, Storage::Dithered);
        let levels = curve(&path, &work()).unwrap();
        assert!(levels.bands().all(|(_, level)| level.is_some()), "{end}");
        let gains = highs(&song, levels, Preset::Balanced);
        assert!(gains.iter().all(|gain| *gain != 0.0), "{end}: {gains:?}");
    }
}
