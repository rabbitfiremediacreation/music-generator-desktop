//! Masters without the control of the low end against values from the code before it existed
//! (commit 39aa6bc7), so that a change to both paths cannot hide.
use crate::{
    mastering::{
        audio::Block,
        render::render,
        tests::{noise, read, write, Studio, RATE},
        track_plan::ROLES,
        Options,
    },
    stems::wave::WaveFormat,
};
use std::f64::consts::TAU;

/// The frames that are compared.
const FRAMES: [usize; 6] = [1_000, 40_000, 90_001, 140_002, 190_003, 230_004];

/// Loudness, true peak and the left channel at `FRAMES`.
type Values = [f64; 8];

/// Booming bass, hits, a chord and hiss as the four tracks of a song.
fn tracks() -> [Block; 4] {
    let mut seed = 11;
    let block = |sample: &mut dyn FnMut(f64) -> f64| -> Block {
        (0..RATE * 6)
            .map(|frame| [sample(f64::from(frame) / f64::from(RATE)); 2])
            .collect()
    };
    let sine = |hz: f64, time: f64| (TAU * hz * time).sin();
    [
        block(&mut |time| 0.1 * sine(440.0, time) + 0.05 * sine(1_320.0, time)),
        block(&mut |time| {
            let loud = if time as u32 % 3 == 2 { 0.5 } else { 0.15 };
            loud * sine(55.0, time)
        }),
        block(&mut |time| {
            let beat = (time * 2.0).fract() / 2.0;
            0.4 * (-beat * 20.0).exp() * (sine(60.0, beat) + 0.2 * noise(&mut seed))
        }),
        block(&mut |time| 0.05 * (sine(277.2, time) + sine(659.3, time) + sine(5_000.0, time))),
    ]
}

/// What the master of the song measures with the control at `low_end` percent.
fn values(separated: bool, low_end: u8) -> Values {
    let studio = Studio::new();
    let folder = studio.folder.path().join("tracks");
    std::fs::create_dir(&folder).unwrap();
    let tracks = tracks();
    for (role, track) in ROLES.iter().zip(&tracks) {
        write(&role.file(&folder), WaveFormat::Float32, RATE, 2, track);
    }
    let song: Block = (0..tracks[0].len())
        .map(|frame| [tracks.iter().map(|track| track[frame][0]).sum(); 2])
        .collect();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &song);
    let options: Options = serde_json::from_str(&format!(
        r#"{{"preset":"punchy","style":"hip_hop","tracks":{separated},"low_end":{low_end}}}"#
    ))
    .unwrap();
    let target = studio.folder.path().join("master.wav");
    let after = render(
        &studio.source(),
        separated.then_some(folder.as_path()),
        studio.folder.path(),
        &target,
        options,
        None,
        &studio.work,
    )
    .unwrap()
    .after;
    let master = read(&target);
    let mut values = [after.loudness.unwrap(); 8];
    values[1] = after.true_peak;
    for (value, frame) in values[2..].iter_mut().zip(FRAMES) {
        *value = master[frame][0];
    }
    values
}

fn assert_close(actual: Values, expected: Values) {
    let close = |(a, b): (&f64, &f64)| (a - b).abs() < 1e-4;
    assert!(actual.iter().zip(&expected).all(close), "{actual:?}");
}

#[test]
fn the_control_changes_this_song() {
    for separated in [false, true] {
        let [off, on] = [0, 100].map(|low_end| values(separated, low_end));
        assert!(off.iter().zip(&on).any(|(off, on)| (off - on).abs() > 0.01));
    }
}

#[test]
fn a_song_without_the_control_sounds_as_before_it_existed() {
    assert_close(
        values(false, 0),
        [
            -12.046006, -1.199296, 0.423545, -0.010769, 0.350302, -0.114442, -0.096555, -0.545281,
        ],
    );
}

#[test]
fn separated_tracks_without_the_control_sound_as_before_it_existed() {
    assert_close(
        values(true, 0),
        [
            -12.089431, -1.199581, 0.457038, -0.070507, 0.360608, -0.105601, -0.061802, -0.516028,
        ],
    );
}
