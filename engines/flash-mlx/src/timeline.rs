//! Where the windows of a song lie and how their audio joins, as in the official
//! `acemusic/timeline.py`: latents and samples at absolute positions.

use crate::model::{decoder::SAMPLES_PER_FRAME, dit::LATENT_WIDTH};
use anyhow::{ensure, Result};
use std::{io::Read, path::Path};

/// Frames a window shares with the audio before it.
pub const CONTEXT: usize = 256;
/// New frames of every window after the first.
pub const HOP: usize = 512;
/// Frames of a full window. The official service renders every window at this size
/// (its `fixed-window` mode, always on), the first one included.
pub const WINDOW: usize = CONTEXT + HOP;
const CHANNELS: usize = 2;
const WIDTH: usize = LATENT_WIDTH as usize;

/// Frames `start..end` of the song, the first `overlap` of them known from the window before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub start: usize,
    pub end: usize,
    pub overlap: usize,
    pub redo: usize,
    pub last: bool,
}

impl Window {
    /// The sample up to which the audio no longer changes: a later window renders the rest again.
    fn stable_end(&self) -> usize {
        let frames = match self.last {
            true => self.end,
            false => self.end.saturating_sub(CONTEXT),
        };
        frames * SAMPLES_PER_FRAME
    }
}

const FILE: &str = "timeline.bin";

fn to_bytes(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

pub fn from_bytes(bytes: &[u8]) -> Vec<f32> {
    let (values, _) = bytes.as_chunks::<4>();
    values.iter().copied().map(f32::from_le_bytes).collect()
}

/// The rendered part of one song. Saved, it continues after a pause or restart.
#[derive(Clone, Debug, Default)]
pub struct Timeline {
    /// Latents of every rendered frame, 128 values each.
    latent: Vec<f32>,
    /// Samples that are final.
    committed: usize,
    /// Interleaved stereo after `committed` that the next window fades out.
    pending: Vec<f32>,
    /// The next window starts a new take: it renders nothing again.
    retake: bool,
}

impl Timeline {
    pub fn frames(&self) -> usize {
        self.latent.len() / WIDTH
    }

    #[cfg(test)]
    pub fn latents(&self) -> &[f32] {
        &self.latent
    }

    pub fn is_empty(&self) -> bool {
        self.latent.is_empty()
    }

    /// Take a song rendered in one piece: all of its audio is final.
    pub fn complete(&mut self, latent: &[f32]) {
        self.latent = latent.to_vec();
        self.committed = self.frames() * SAMPLES_PER_FRAME;
    }

    pub fn committed(&self) -> usize {
        self.committed
    }

    /// Write the timeline into `directory`, replacing the saved one in a single step.
    pub fn save(&self, directory: &Path) -> Result<()> {
        let header = [
            self.committed as u64,
            u64::from(self.retake),
            self.latent.len() as u64,
        ];
        let mut bytes: Vec<u8> = header
            .iter()
            .flat_map(|field| field.to_le_bytes())
            .collect();
        bytes.extend(to_bytes(&self.latent));
        bytes.extend(to_bytes(&self.pending));
        let temporary = directory.join(format!("{FILE}.tmp"));
        std::fs::write(&temporary, bytes)?;
        Ok(std::fs::rename(temporary, directory.join(FILE))?)
    }

    /// The timeline saved in `directory`, or an empty one when the song has none yet.
    pub fn load(directory: &Path) -> Result<Self> {
        let Ok(mut file) = std::fs::File::open(directory.join(FILE)) else {
            return Ok(Self::default());
        };
        let mut field = || -> Result<usize> {
            let mut bytes = [0; 8];
            file.read_exact(&mut bytes)?;
            Ok(u64::from_le_bytes(bytes) as usize)
        };
        let (committed, retake, latents) = (field()?, field()? != 0, field()?);
        let mut rest = Vec::new();
        file.read_to_end(&mut rest)?;
        ensure!(
            latents % WIDTH == 0 && rest.len() >= latents * 4 && rest.len() % (4 * CHANNELS) == 0,
            "The saved timeline is damaged"
        );
        Ok(Self {
            latent: from_bytes(&rest[..latents * 4]),
            committed,
            pending: from_bytes(&rest[latents * 4..]),
            retake,
        })
    }

    /// The next window once `available` frames of music are written; `closed` means no more
    /// will follow. Up to `redo` frames of its overlap are rendered again and faded in.
    /// `None` while there is nothing to render yet.
    pub fn next(&self, available: usize, closed: bool, redo: usize) -> Option<Window> {
        let rendered = self.frames();
        if available <= rendered {
            return None;
        }
        let overlap = rendered.min(CONTEXT);
        let target = rendered - overlap + WINDOW;
        if !closed && available < target {
            return None;
        }
        let end = available.min(target);
        Some(Window {
            start: rendered - overlap,
            end,
            overlap,
            redo: if self.retake { 0 } else { overlap.min(redo) },
            last: closed && end == available,
        })
    }

    /// Latents of the window's overlap.
    pub fn overlap(&self, window: &Window) -> &[f32] {
        &self.latent[window.start * WIDTH..(window.start + window.overlap) * WIDTH]
    }

    /// The first sample the decoder has to deliver for `window`, counted from its start.
    pub fn decode_from(&self, window: &Window) -> usize {
        self.committed - window.start * SAMPLES_PER_FRAME
    }

    /// Take a rendered window: `latent` for all of its frames, `audio` from `decode_from` on.
    /// Returns the samples that became final, which start at the old `committed`.
    pub fn accept(&mut self, window: &Window, latent: &[f32], audio: Vec<f32>) -> Result<Vec<f32>> {
        let frames = window.end - window.start;
        let from = self.decode_from(window);
        ensure!(
            self.frames() == window.start + window.overlap && latent.len() == frames * WIDTH,
            "The window does not continue the rendered audio"
        );
        ensure!(
            audio.len() == (frames * SAMPLES_PER_FRAME - from) * CHANNELS,
            "The decoded window has the wrong length"
        );
        let mut audio = audio;
        let fade = self.pending.len().min(audio.len()) / CHANNELS;
        let faded = audio.iter_mut().zip(&self.pending).take(fade * CHANNELS);
        for (index, (sample, held)) in faded.enumerate() {
            // The weights run from 0 to 1 inclusive over the faded frames.
            let weight = (index / CHANNELS) as f32 / (fade - 1).max(1) as f32;
            *sample = (1.0 - weight) * held + weight * *sample;
        }
        let stable = window.stable_end().saturating_sub(self.committed);
        let count = stable.min(audio.len() / CHANNELS);
        self.pending = audio.split_off(count * CHANNELS);
        self.committed += count;
        self.latent.truncate(window.start * WIDTH);
        self.latent.extend_from_slice(latent);
        self.retake = false;
        Ok(audio)
    }

    /// The music ended exactly on a rendered window: what was held back is final. A new take
    /// without new music holds only the old ending, which does not belong to it.
    pub fn finish(&mut self) -> Result<Vec<f32>> {
        ensure!(
            !self.retake,
            "The model wrote no new music after the kept part"
        );
        self.committed += self.pending.len() / CHANNELS;
        Ok(std::mem::take(&mut self.pending))
    }

    /// A new take from `frame` on. `audio` is the song so far; its samples after the cut fade
    /// into the new take.
    pub fn fork(&self, frame: usize, audio: &[f32]) -> Result<Self> {
        let sample = frame * SAMPLES_PER_FRAME;
        ensure!(
            frame.is_multiple_of(2) && frame <= self.frames() && sample <= self.committed,
            "A retake starts at an even frame inside the finished audio"
        );
        let end = (sample + CONTEXT * SAMPLES_PER_FRAME).min(audio.len() / CHANNELS);
        Ok(Self {
            latent: self.latent[..frame * WIDTH].to_vec(),
            committed: sample,
            pending: audio[sample * CHANNELS..end * CHANNELS].to_vec(),
            retake: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(timeline: &mut Timeline, window: &Window) -> Vec<f32> {
        let frames = window.end - window.start;
        let samples = frames * SAMPLES_PER_FRAME - timeline.decode_from(window);
        let latent = vec![window.end as f32; frames * WIDTH];
        let mut latent = latent;
        latent[..window.overlap * WIDTH].copy_from_slice(timeline.overlap(window));
        timeline
            .accept(window, &latent, vec![1.0; samples * CHANNELS])
            .unwrap()
    }

    #[test]
    fn windows_follow_the_official_schedule() {
        let mut timeline = Timeline::default();
        assert_eq!(timeline.next(767, false, 16), None);
        let mut windows = Vec::new();
        let mut written = 0;
        while let Some(window) = timeline.next(1853, true, 16) {
            written += render(&mut timeline, &window).len() / CHANNELS;
            windows.push((window.start, window.end, window.overlap, window.redo));
        }
        assert_eq!(
            windows,
            [
                (0, 768, 0, 0),
                (512, 1280, 256, 16),
                (1024, 1792, 256, 16),
                (1536, 1853, 256, 16)
            ]
        );
        assert_eq!(written, 1853 * SAMPLES_PER_FRAME);
        assert_eq!(timeline.committed(), written);
        assert!(timeline.finish().unwrap().is_empty());
    }

    #[test]
    fn a_song_rendered_in_one_piece_can_be_taken_up_again() {
        let mut timeline = Timeline::default();
        assert!(timeline.is_empty());
        timeline.complete(&vec![0.0; 1001 * WIDTH]);
        assert_eq!(timeline.committed(), 1001 * SAMPLES_PER_FRAME);
        assert_eq!(timeline.next(1001, true, 16), None);
        let audio = vec![0.5; 1001 * SAMPLES_PER_FRAME * CHANNELS];
        let take = timeline.fork(300, &audio).unwrap();
        assert!(!take.is_empty());
        let window = take.next(1001, true, 32).unwrap();
        assert_eq!((window.start, window.redo), (44, 0));
    }

    #[test]
    fn the_overlap_renders_as_many_frames_again_as_asked() {
        let mut timeline = Timeline::default();
        let first = timeline.next(768, false, 32).unwrap();
        render(&mut timeline, &first);
        for redo in [12, 16, 32] {
            assert_eq!(timeline.next(1280, false, redo).unwrap().redo, redo);
        }
    }

    #[test]
    fn the_held_back_audio_fades_into_the_next_window() {
        let mut timeline = Timeline::default();
        let first = timeline.next(768, false, 16).unwrap();
        timeline
            .accept(
                &first,
                &vec![0.0; 768 * WIDTH],
                vec![0.0; 768 * SAMPLES_PER_FRAME * CHANNELS],
            )
            .unwrap();
        assert_eq!(timeline.committed(), 512 * SAMPLES_PER_FRAME);
        let second = timeline.next(1280, false, 16).unwrap();
        let stable = render(&mut timeline, &second);
        let last = CONTEXT * SAMPLES_PER_FRAME - 1;
        assert_eq!((stable[0], stable[last * CHANNELS]), (0.0, 1.0));
        assert!(stable[last * CHANNELS / 2] > 0.4 && stable[last * CHANNELS / 2] < 0.6);
        assert_eq!(timeline.committed(), 1024 * SAMPLES_PER_FRAME);
    }

    #[test]
    fn a_saved_timeline_continues_where_it_stopped() {
        let directory = std::env::temp_dir().join(format!("flash-timeline-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        assert_eq!(Timeline::load(&directory).unwrap().frames(), 0);
        let mut timeline = Timeline::default();
        let first = timeline.next(768, false, 16).unwrap();
        render(&mut timeline, &first);
        timeline.save(&directory).unwrap();
        let loaded = Timeline::load(&directory).unwrap();
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(
            (
                loaded.committed,
                loaded.retake,
                &loaded.latent,
                &loaded.pending
            ),
            (
                timeline.committed,
                false,
                &timeline.latent,
                &timeline.pending
            )
        );
        assert_eq!(loaded.next(1280, false, 16), timeline.next(1280, false, 16));
    }

    #[test]
    fn a_retake_keeps_the_audio_before_the_cut() {
        let mut timeline = Timeline::default();
        while let Some(window) = timeline.next(1000, true, 16) {
            render(&mut timeline, &window);
        }
        let audio = vec![0.5; 1000 * SAMPLES_PER_FRAME * CHANNELS];
        let take = timeline.fork(300, &audio).unwrap();
        assert_eq!(
            (take.frames(), take.committed()),
            (300, 300 * SAMPLES_PER_FRAME)
        );
        let window = take.next(1000, true, 16).unwrap();
        assert_eq!((window.start, window.end, window.redo), (44, 812, 0));
        assert!(timeline.fork(301, &audio).is_err());
    }

    #[test]
    fn a_retake_without_new_music_is_refused_and_a_short_one_fits_its_music() {
        let mut timeline = Timeline::default();
        while let Some(window) = timeline.next(1000, true, 16) {
            render(&mut timeline, &window);
        }
        let audio = vec![0.5; 1000 * SAMPLES_PER_FRAME * CHANNELS];
        let mut empty = timeline.fork(300, &audio).unwrap();
        assert_eq!(empty.next(300, true, 16), None);
        assert!(empty.finish().is_err());
        let mut short = timeline.fork(300, &audio).unwrap();
        let window = short.next(301, true, 16).unwrap();
        render(&mut short, &window);
        assert!(short.finish().unwrap().is_empty());
        assert_eq!(short.committed(), 301 * SAMPLES_PER_FRAME);
    }
}
