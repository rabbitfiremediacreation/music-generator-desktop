//! Files that only their content tells apart.
use super::*;
use crate::{
    error::Error,
    mastering::tests::{write, Studio, RATE},
    stems::wave::WaveFormat,
};
use std::time::SystemTime;

/// One second of silence, then one second at `level`, as a file that was written long ago.
fn late_start(file: &Path, level: f64) {
    let frames = (0..2 * RATE)
        .map(|frame| [if frame < RATE { 0.0 } else { level }; 2])
        .collect();
    write(file, WaveFormat::Float32, RATE, 2, &frames);
    let file = File::options().write(true).open(file).unwrap();
    file.set_modified(SystemTime::UNIX_EPOCH).unwrap();
}

#[test]
fn tracks_with_the_same_length_time_and_beginning_keep_their_own_profile() {
    let studio = Studio::new();
    let [quiet, loud] = [("quiet.wav", 0.1), ("loud.wav", 0.5)].map(|(name, level)| {
        let file = studio.folder.path().join(name);
        late_start(&file, level);
        file
    });
    let [first, second] = [&quiet, &loud].map(|file| std::fs::metadata(file).unwrap());
    assert_eq!(first.len(), second.len());
    assert_eq!(first.modified().unwrap(), second.modified().unwrap());
    let [first, second] = [&quiet, &loud].map(|file| key(file, &studio.work).unwrap());
    assert_ne!(first, second);
    let [first, second] = [&quiet, &loud].map(|file| measured(file, &studio.work).unwrap());
    assert!(first.true_peak < second.true_peak);
}

#[test]
fn a_linked_copy_shares_the_measurement() {
    let studio = Studio::new();
    let copy = studio.folder.path().join("copy.wav");
    late_start(&studio.source(), 0.1);
    std::fs::hard_link(studio.source(), &copy).unwrap();
    let [first, second] = [&studio.source(), &copy].map(|file| key(file, &studio.work).unwrap());
    assert_eq!(first, second);
}

#[test]
fn a_cancelled_work_stops_before_the_file_is_read() {
    let studio = Studio::new();
    late_start(&studio.source(), 0.1);
    studio.work.cancel.cancel();
    assert!(matches!(
        key(&studio.source(), &studio.work),
        Err(Error::Cancelled)
    ));
}
