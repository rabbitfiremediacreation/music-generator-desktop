//! Masters of a wide song without the TikTok optimization against values from the code before it
//! existed (commit 8e43d588), so that stored masters keep their sound.
use crate::{
    mastering::{
        audio::Block,
        render::render,
        tests::{music, read, write, Studio, RATE},
        track_plan::ROLES,
        Options,
    },
    stems::wave::WaveFormat,
};

/// The frames that are compared.
const FRAMES: [usize; 4] = [1_000, 60_001, 120_002, 170_003];

/// Loudness, true peak and both channels at `FRAMES`.
type Values = [f64; 10];

/// What the master of a song with wide chords and hiss measures.
fn values(separated: bool) -> Values {
    let studio = Studio::new();
    let folder = studio.folder.path().join("tracks");
    std::fs::create_dir(&folder).unwrap();
    let song = music(4.0, RATE, 0.3, 0.2);
    for role in ROLES {
        let share: Block = song
            .iter()
            .map(|pair| pair.map(|sample| sample / 4.0))
            .collect();
        write(&role.file(&folder), WaveFormat::Float32, RATE, 2, &share);
    }
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &song);
    let options: Options = serde_json::from_str(&format!(
        r#"{{"preset":"balanced","style":"neutral","loudness":"streaming","tracks":{separated}}}"#
    ))
    .unwrap();
    let target = studio.folder.path().join("master.wav");
    let measured = render(
        &studio.source(),
        separated.then_some(folder.as_path()),
        studio.folder.path(),
        &target,
        options,
        None,
        &studio.work,
    )
    .unwrap();
    let master = read(&target);
    let mut values = [measured.after.loudness.unwrap(), measured.after.true_peak].to_vec();
    values.extend(FRAMES.iter().flat_map(|frame| master[*frame]));
    values.try_into().unwrap()
}

#[test]
fn a_master_without_the_optimization_sounds_as_before() {
    for (separated, before) in [
        (
            false,
            [
                -14.0, -2.486162, 0.1145, 0.131553, -0.047333, -0.017072, -0.094992, -0.167448,
                -0.00807, -0.055692,
            ],
        ),
        (
            true,
            [
                -14.0, -2.630979, 0.109315, 0.123798, -0.053881, -0.026477, -0.097201, -0.168979,
                -0.008232, -0.057488,
            ],
        ),
    ] {
        let now = values(separated);
        let close = |(now, before): (&f64, &f64)| (now - before).abs() < 1e-4;
        assert!(now.iter().zip(&before).all(close), "{separated}: {now:?}");
    }
}
