//! A master becomes as wide as the songs of its curve, within the limits of the preset.
use super::*;
use crate::mastering::{
    audio::Block,
    own_curves::measure::median,
    tests::{music, read, separate, tone, write as write_song, Studio},
    LoudnessTarget, TikTok,
};

const SECONDS: f64 = 6.0;
/// What an equalizer or compressor may add to the measured width on its way.
const CLOSE: f64 = 1.0;

/// A song whose sides are `side` times as loud as usual.
fn song(side: f64) -> Block {
    music(SECONDS, RATE, 0.2, side)
}

/// A studio whose source is `song`, and how wide it is.
fn holding(song: &Block) -> (Studio, f64) {
    let studio = Studio::new();
    write_song(&studio.source(), WaveFormat::Float32, RATE, 2, song);
    let side = measure(&studio.source(), &studio.work).unwrap().side;
    (studio, side)
}

/// "Balanced" towards the tonal balance of `studio` itself, so that only the width can differ.
fn as_wide_as(studio: &Studio, side: Option<f64>) -> Options {
    let mut options = towards(curve(&studio.source(), &studio.work).unwrap());
    options.curve.as_mut().unwrap().side = side;
    options.loudness = LoudnessTarget::Streaming;
    options
}

/// The width of a master, and the master itself.
fn mastered(studio: &Studio, tracks: Option<&Path>, options: Options) -> (f64, Block) {
    let (_, file) = studio.master_with(tracks, options);
    let side = measure(&file, &studio.work).unwrap().side;
    (side, read(&file))
}

#[test]
fn a_master_becomes_as_wide_as_the_reference_up_to_the_limit_of_the_preset() {
    let (studio, before) = holding(&song(0.3));
    let most = Preset::Balanced.target().side.gain(-100.0);
    for (more, expected) in [(3.0, 3.0), (most + 6.0, most), (0.0, 0.0), (-6.0, 0.0)] {
        let (after, _) = mastered(&studio, None, as_wide_as(&studio, Some(before + more)));
        let gained = after - before;
        assert!((gained - expected).abs() < CLOSE, "{more}: {gained}");
    }
}

#[test]
fn separated_tracks_reach_the_reference_without_passing_it() {
    let song = song(0.3);
    let (studio, before) = holding(&song);
    let tracks = separate(&studio, "other", &song);
    let width = |side| {
        let options = Options {
            tracks: true,
            ..as_wide_as(&studio, side)
        };
        mastered(&studio, Some(&tracks), options).0 - before
    };
    let reached = width(Some(before + 3.0));
    assert!((reached - 3.0).abs() < CLOSE, "{reached}");
    let kept = width(Some(before));
    assert!(kept.abs() < CLOSE, "{kept}");
}

#[test]
fn widening_towards_a_reference_leaves_the_tonal_balance_in_mono() {
    let song = song(0.3);
    let (studio, before) = holding(&song);
    let separated = separate(&studio, "other", &song);
    for tracks in [None, Some(separated.as_path())] {
        let in_mono = |more| {
            let options = Options {
                tracks: tracks.is_some(),
                ..as_wide_as(&studio, Some(before + more))
            };
            let (_, master) = mastered(&studio, tracks, options);
            [80.0, 220.0, 659.3, 1318.5].map(|frequency| tone(&master, frequency, RATE))
        };
        let (narrow, wide) = (in_mono(0.0), in_mono(5.0));
        let changes: Vec<f64> = narrow.iter().zip(wide).map(|(a, b)| b - a).collect();
        for change in &changes {
            assert!((change - changes[0]).abs() < 0.5, "{changes:?}");
            assert!((-2.0..0.5).contains(change), "{changes:?}");
        }
    }
}

#[test]
fn a_song_made_for_tiktok_is_not_widened_towards_a_reference() {
    let (studio, before) = holding(&song(0.3));
    let options = Options {
        tiktok: TikTok::FullStereo,
        ..as_wide_as(&studio, Some(before + 5.0))
    };
    let gained = mastered(&studio, None, options).0 - before;
    assert!(gained < CLOSE, "{gained}");
}

#[test]
fn a_curve_without_a_width_keeps_the_one_of_the_preset_and_is_saved_as_before() {
    let old = r#"{"id":"4d2b6e0a-0000-4000-8000-000000000001"}"#;
    let curve: OwnCurve = serde_json::from_str(old).unwrap();
    assert_eq!(curve.side, None);
    assert!(!serde_json::to_string(&curve).unwrap().contains("side"));
    let options = Options {
        curve: Some(curve),
        ..Options::default()
    };
    for side in [-30.0, -9.0, -5.0] {
        let preset = Options::default().side().gain(side);
        assert_eq!(options.side().gain(side), preset);
    }
}

#[tokio::test]
async fn one_mono_song_does_not_move_the_width_of_several() {
    let (root, state) = studio();
    let file = |name: &str, side: f64| {
        let path = root.path().join(name);
        write_song(&path, WaveFormat::Float32, RATE, 2, &song(side));
        Reference::File(path)
    };
    let songs = [file("a.wav", 0.3), file("b.wav", 0.32), file("c.wav", 0.0)];
    let mut sides = Vec::new();
    for (name, songs) in [
        ("Alone", &songs[..1]),
        ("All", &songs),
        ("Mono", &songs[2..]),
    ] {
        let entry = compute(&state, name, songs).await.unwrap();
        assert!(entry.width);
        let options = state.db.resolve_curve(aiming_for(entry.id)).unwrap();
        sides.push(options.curve.unwrap().side.unwrap());
    }
    assert!((sides[0] - sides[1]).abs() < 0.1, "{sides:?}");
    assert_eq!(sides[2], -60.0);
}

#[test]
fn an_even_number_of_songs_meets_between_the_two_in_the_middle() {
    assert_eq!(median(vec![-60.0, -8.0, -2.0, -6.0]), -7.0);
    assert_eq!(median(vec![-3.0]), -3.0);
}
