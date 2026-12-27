//! Masters of real separated songs with the dynamic equalizer on their tracks, and what it does to
//! the other tracks. The folders are those of `mastering/listening.rs`.
use super::{
    listening::{clear, effect},
    proposal::propose,
    DynamicEq, DynamicEqBands,
};
use crate::{
    mastering::{
        audio::Source,
        bleed::changes,
        curve_listening::{folder, work},
        listening::songs,
        render::{measure, render},
        track_plan::Role,
        LoudnessTarget, Options, Style,
    },
    signal::biquad::amplitude,
};
use std::path::Path;

/// Per song the whole master of today (`A`), with the proposal for vocals and accompaniment (`B`)
/// and with a clear band on the vocals as someone might set it by hand (`C`). The comparison page
/// cuts them and matches their loudness.
#[test]
#[ignore = "needs real separated songs"]
fn masters_with_a_dynamic_equalizer_on_tracks() {
    let out = folder("MUSIC_MASTER_TRACKS_OUT");
    let desk = tempfile::tempdir().unwrap();
    for song in songs() {
        let name = song.file_name().unwrap().to_string_lossy().into_owned();
        let proposal = |role: Role| propose(&role.file(&song), &work()).unwrap();
        let variants = [
            ("A-heute", DynamicEq::OFF),
            (
                "B-vorschlag",
                DynamicEq {
                    vocals: proposal(Role::Vocals),
                    other: proposal(Role::Other),
                    ..DynamicEq::OFF
                },
            ),
            (
                "C-von-hand",
                DynamicEq {
                    vocals: clear(&Role::Vocals.file(&song)),
                    ..DynamicEq::OFF
                },
            ),
        ];
        for (label, dynamic_eq) in variants {
            for role in [Role::Vocals, Role::Other] {
                describe(
                    &song,
                    role,
                    dynamic_eq.track(role),
                    &format!("{name}-{label}"),
                );
            }
            let options = Options {
                style: Some(Style::Neutral),
                loudness: LoudnessTarget::Streaming,
                tracks: true,
                dynamic_eq,
                ..Options::default()
            };
            let source = song.join("original.wav");
            let target = out.join(format!("{name}-{label}.wav"));
            let tracks = Some(song.as_path());
            render(
                &source,
                tracks,
                desk.path(),
                &target,
                options,
                None,
                &work(),
            )
            .unwrap();
        }
    }
}

/// Prints the bands of one track, how often they act and how much they change the other tracks,
/// compared with "Mix anpassen" at +3 dB.
fn describe(song: &Path, role: Role, bands: DynamicEqBands, label: &str) {
    if bands == DynamicEqBands::NONE {
        return println!("{label}\t{}\tno band", role.name());
    }
    let file = role.file(song);
    let (share, level) = effect(&file, &bands);
    let rate = f64::from(Source::open(&file).unwrap().rate);
    let loudness = measure(&file, &work()).unwrap().loudness;
    let stages = bands.stage(loudness, rate).into_iter().collect();
    let (changes, raw) = changes(song, role, vec![stages], &work());
    let reference = raw.foreign + 20.0 * (amplitude(3.0) - 1.0_f64).log10();
    println!(
        "{label}\t{}\t{bands:?}\tacts {:.1} % of the time, change {level:.1} dB, crosstalk {:+.1} dB",
        role.name(),
        share * 100.0,
        changes[0].foreign - reference
    );
}
