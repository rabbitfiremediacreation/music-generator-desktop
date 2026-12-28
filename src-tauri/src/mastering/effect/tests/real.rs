//! The way of a song through the real host. Needs the app that
//! `scripts/desktop/test-vst3-mastering.mjs` builds around these tests.
use super::*;
use std::path::PathBuf;
use vst3_host_client::{Failure, Scan};

/// Find the plug-ins of the host tests, and store them like the search of the app.
pub(crate) fn search(root: &Path) -> Effects {
    let folders = [PathBuf::from(std::env::var("VST3_PLUGINS").unwrap())];
    let job = Scan {
        folders: &folders,
        limit: std::time::Duration::from_secs(3),
    };
    Effects::replace(root, vst3_host_client::scan(&job, || false).unwrap()).unwrap()
}

pub(crate) fn chosen(effects: &Effects, name: &str) -> Effect {
    let effect = effects.effects.iter().find(|effect| effect.name == name);
    let effect = effect.unwrap();
    Effect {
        id: effect.id.clone(),
        name: effect.name.clone(),
        vendor: effect.vendor.clone(),
        state: None,
    }
}

#[test]
#[ignore = "needs the host next to the app"]
fn a_song_is_mastered_with_a_real_effect() {
    let studio = Studio::new();
    let effects = search(studio.folder.path());
    let song = sines(4.0, &[(200.0, 0.2), (3_000.0, 0.05)]);
    // Mono, as the effect turns it into stereo.
    write(&studio.source(), WaveFormat::Pcm24, 44_100, 1, &song);
    let master = |name: &str| {
        let insert = Insert::new(chosen(&effects, name), 90.0);
        let target = studio.folder.path().join("master.wav");
        crate::mastering::render::render(
            &studio.source(),
            None,
            studio.folder.path(),
            &target,
            Options::default(),
            Some(&insert),
            &studio.work,
        )
        .map(|measured| (measured, read(&target).len()))
    };
    let (measured, frames) = master("mda Overdrive").unwrap();
    assert_eq!(frames, song.len());
    assert_eq!(measured.effect.as_deref(), Some("mda Overdrive"));
    for (name, code) in [
        ("Crash", "effect_crashed"),
        ("No Numbers", "effect_processing"),
    ] {
        let Err(failed) = master(name) else {
            panic!("{name} succeeded");
        };
        assert_eq!(failed.to_string(), code);
    }
    let missing = host::error(Failure::ServiceLost).to_string();
    assert_eq!(missing, "effect_service_lost");
}
