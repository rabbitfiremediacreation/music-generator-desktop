//! Masters for listening to the TikTok optimization. `MUSIC_MASTER_SONGS_QA` names a folder of WAV
//! files, the masters land in `MUSIC_MASTER_SONGS_OUT`.
use crate::mastering::{
    curve_listening::{folder, songs, work},
    render::render,
    Amount, LoudnessTarget, Options, Style, TikTok,
};

/// Per song the streaming master without the optimization (`A`) and with each of its levels
/// (`B` to `D`), from the stereo mix with the neutral curve.
#[test]
#[ignore = "needs real songs"]
fn masters_for_tiktok() {
    let out = folder("MUSIC_MASTER_SONGS_OUT");
    let desk = tempfile::tempdir().unwrap();
    for song in songs() {
        let name = song.file_stem().unwrap().to_string_lossy().into_owned();
        for (label, tiktok) in [
            ("A-off", TikTok::Off),
            ("B-full-stereo", TikTok::FullStereo),
            ("C-mono-highs", TikTok::MonoHighs),
            ("D-mono", TikTok::Mono),
        ] {
            let options = Options {
                style: Some(Style::Neutral),
                low_end: Amount(50),
                loudness: LoudnessTarget::Streaming,
                tiktok,
                ..Options::default()
            };
            let target = out.join(format!("{name}-{label}.wav"));
            render(&song, None, desk.path(), &target, options, None, &work()).unwrap();
        }
    }
}
