mod export;
mod import;
#[cfg(unix)]
mod jobs;
mod library;
mod options;
mod origin;
mod store;
mod weights;

use super::{
    dataset::{ClipChange, Dataset, RecordingChange, Split, UsageRight},
    import as importing,
};
use crate::{db::Database, mastering::audio::Sink, state::AppState, stems::wave::WaveFormat};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const RATE: u32 = 8_000;

/// An app with an empty library and one empty dataset, apart from the files of the user.
struct Studio {
    state: AppState,
    dataset: String,
    root: TempDir,
}

impl Studio {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(&root.path().join("data")).unwrap();
        let dataset = db.create_training_dataset("Night songs").unwrap();
        let state = AppState::new(db, root.path().join("resources"));
        Self {
            state,
            dataset,
            root,
        }
    }

    fn db(&self) -> &Database {
        &self.state.db
    }

    fn dataset(&self) -> Dataset {
        self.db().training_dataset(&self.dataset).unwrap()
    }

    /// A file of the user with a tone that no other `pitch` shares.
    fn file(&self, name: &str, pitch: u32, seconds: u32) -> PathBuf {
        let path = self.root.path().join(name);
        write_tone(&path, pitch, seconds);
        path
    }

    async fn add(&self, path: &Path) -> crate::error::Result<()> {
        importing::file(&self.state, &self.dataset, path).await
    }

    /// A dataset of tones that has everything a training needs.
    async fn ready(recordings: u32, seconds: u32) -> Self {
        let studio = Self::new();
        for index in 0..recordings {
            let path = studio.file(&format!("Take {index}.wav"), 200 + index, seconds);
            studio.add(&path).await.unwrap();
        }
        for recording in studio.dataset().recordings {
            let right = RecordingChange {
                usage_right: Some(UsageRight::Own),
                ..Default::default()
            };
            studio
                .db()
                .update_training_recording(&recording.id, &right)
                .unwrap();
            studio.caption(&recording.clips[0].id, &recording.name);
        }
        studio
    }

    fn caption(&self, clip: &str, caption: &str) {
        let change = ClipChange {
            caption: Some(caption.into()),
            ..Default::default()
        };
        self.db().update_training_clip(clip, &change).unwrap();
    }

    fn copies(&self) -> usize {
        std::fs::read_dir(super::recordings(&self.db().root)).map_or(0, Iterator::count)
    }
}

fn write_tone(path: &Path, pitch: u32, seconds: u32) {
    let frames = RATE * seconds;
    let mut sink = Sink::create(path, WaveFormat::Pcm16, u64::from(frames), RATE, 1).unwrap();
    let tone = (0..frames)
        .map(|frame| {
            let turn = f64::from(frame) * f64::from(pitch) / f64::from(RATE);
            [(turn * std::f64::consts::TAU).sin() * 0.5; 2]
        })
        .collect::<Vec<_>>();
    sink.write(&tone).unwrap();
    sink.finish().unwrap();
}

fn splits(dataset: &Dataset) -> Vec<Split> {
    dataset.recordings.iter().map(|item| item.split).collect()
}
