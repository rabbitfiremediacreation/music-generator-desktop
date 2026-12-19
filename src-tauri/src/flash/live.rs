//! State of the song being generated, for the preview and the pause, resume and stop buttons.
use super::api::{Action, Client, Status, BYTES_PER_FRAME, MAX_PCM_FRAMES, SAMPLE_RATE};
use crate::error::{message, Result};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct LiveStatus {
    song_id: String,
    status: Status,
    /// Frames the service has confirmed. Only these can be fetched.
    pub(super) frames: u64,
    sample_rate: u64,
    pub(super) score: Option<String>,
    /// A partial song will be kept as a draft.
    pub(super) keep: bool,
}

struct Current {
    status: LiveStatus,
    session: String,
    client: Client,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Control {
    Pause,
    Resume,
    StopAndKeep,
}

#[derive(Default)]
pub(crate) struct Live {
    current: Mutex<Option<Current>>,
}

impl Live {
    pub(super) fn begin(&self, song: &str, session: &str, client: &Client) {
        *self.current.lock().unwrap() = Some(Current {
            status: LiveStatus {
                song_id: song.into(),
                status: Status::Queued,
                frames: 0,
                sample_rate: SAMPLE_RATE,
                score: None,
                keep: false,
            },
            session: session.into(),
            client: client.clone(),
        });
    }

    pub(super) fn clear(&self) {
        *self.current.lock().unwrap() = None;
    }

    pub(super) fn update(&self, status: Status, frames: u64, score: Option<&str>) {
        if let Some(current) = self.current.lock().unwrap().as_mut() {
            current.status.status = status;
            current.status.frames = frames;
            if current.status.score.as_deref() != score {
                current.status.score = score.map(str::to_owned);
            }
        }
    }

    pub(super) fn keeps_draft(&self) -> bool {
        self.status().is_some_and(|status| status.keep)
    }

    pub fn status(&self) -> Option<LiveStatus> {
        let current = self.current.lock().unwrap();
        current.as_ref().map(|current| current.status.clone())
    }

    fn connection(&self, song: &str) -> Result<(Client, String, u64)> {
        let current = self.current.lock().unwrap();
        current
            .as_ref()
            .filter(|current| current.status.song_id == song)
            .map(|current| {
                (
                    current.client.clone(),
                    current.session.clone(),
                    current.status.frames,
                )
            })
            .ok_or_else(|| message("flash_not_playing"))
    }

    /// Fetch confirmed audio as interleaved 32-bit float stereo, bounded to one service request.
    pub async fn pcm(&self, song: &str, start: u64, frames: u64) -> Result<Vec<u8>> {
        let (client, session, committed) = self.connection(song)?;
        let end = start
            .saturating_add(frames.min(MAX_PCM_FRAMES))
            .min(committed);
        if start >= end {
            return Ok(Vec::new());
        }
        let bytes = client.pcm(&session, start, end).await?;
        if bytes.len() as u64 != (end - start) * BYTES_PER_FRAME {
            return Err(message("flash_audio_invalid"));
        }
        Ok(bytes)
    }

    pub async fn control(&self, song: &str, control: Control) -> Result<()> {
        let (client, session, frames) = self.connection(song)?;
        let action = match control {
            Control::Pause => Action::Pause,
            Control::Resume => Action::Resume,
            Control::StopAndKeep if frames == 0 => return Err(message("flash_no_audio_yet")),
            Control::StopAndKeep => Action::Stop,
        };
        // The worker must know the intent before it can see the stopped state.
        self.set_keep(song, control == Control::StopAndKeep);
        let result = client.control(&session, action).await;
        if result.is_err() {
            self.set_keep(song, false);
        }
        result.map(|_| ())
    }

    fn set_keep(&self, song: &str, keep: bool) {
        if let Some(current) = self.current.lock().unwrap().as_mut() {
            if current.status.song_id == song {
                current.status.keep = keep;
            }
        }
    }
}
