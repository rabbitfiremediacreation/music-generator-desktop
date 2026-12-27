//! Typed client for the official local service. It only ever talks to the loopback interface.
use super::{precision::DitPrecision, sampler::Sampler, sampling::Sampling};
use crate::error::{message, Error, Result};
use reqwest::{Method, StatusCode};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

pub(super) const SAMPLE_RATE: u64 = 48_000;
/// 32-bit float, stereo.
pub(super) const BYTES_PER_FRAME: u64 = 8;
pub(super) const MAX_PCM_FRAMES: u64 = 32 * SAMPLE_RATE;
const EVENT_PAGE: usize = 256;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const EXPORT_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Clone)]
pub(super) struct Client {
    http: reqwest::Client,
    base: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Identity {
    pub service: String,
    pub version: String,
}

/// Launch options the service reports about itself.
#[derive(Debug, Deserialize)]
pub(super) struct Launched {
    #[serde(default)]
    pub out: String,
    #[serde(default)]
    pub models: String,
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct Info {
    pub readiness: String,
    pub lm_backend: Option<String>,
    pub flash_precision: Option<String>,
    pub audio_backend: Option<String>,
    pub audio_device: Option<String>,
    /// The LoRA the language model computes with, known once the service is ready.
    pub lora: Option<Applied>,
    /// Only from the app's own engine, and only since it can compute with others than the default.
    pub dit_precision: Option<DitPrecision>,
    pub low_vram: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Applied {
    pub sha256: String,
    pub scale: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Status {
    Created,
    Queued,
    Running,
    Pausing,
    Paused,
    Stopped,
    Complete,
    Failed,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Deserialize)]
pub(super) struct Session {
    pub id: String,
    pub status: Status,
}

#[derive(Debug, Deserialize)]
pub(super) struct Listed {
    pub id: String,
    pub seed: Option<i64>,
}

#[derive(Deserialize)]
struct Library {
    sessions: Vec<Listed>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Event {
    pub seq: u64,
    #[serde(flatten)]
    pub kind: EventKind,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub(super) enum EventKind {
    Metadata {
        metadata: Value,
    },
    Abc {
        text: String,
    },
    AbcFinal {
        text: String,
    },
    Audio {
        end: u64,
    },
    Error {
        message: Option<String>,
    },
    #[serde(other)]
    Other,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Stage {
    /// Frames of music written for a song that is rendered in one pass.
    Music,
    /// Steps of the current rendering pass. The publisher's service does not count them for Flash.
    Dit,
    #[serde(other)]
    Other,
}

/// How far the current stage is. The service forgets it once audio is there.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub(super) struct StageProgress {
    pub stage: Stage,
    pub current: u32,
    pub total: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Events {
    pub events: Vec<Event>,
    pub status: Status,
    pub progress: Option<StageProgress>,
}

impl Events {
    /// A full page means that more events may already be waiting.
    pub fn is_full(&self) -> bool {
        self.events.len() >= EVENT_PAGE
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Pause,
    Resume,
    Stop,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub(super) struct Create {
    pub caption: String,
    pub lyrics: String,
    pub seed: i64,
    pub steps: u64,
    pub cfg_scale: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abc: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_semitones: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_octaves: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bpm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyscale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timesignature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_caption: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plan_caption_prompt: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling: Option<Sampling>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redo: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub streaming: Option<bool>,
}

/// Length and text of the whole song when a retake goes past the old end.
#[derive(Debug, PartialEq, Serialize)]
pub(super) struct Extension {
    pub duration: f64,
    pub lyrics: String,
}

#[derive(Serialize)]
struct Retake<'a> {
    seconds: f64,
    seed: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    extend: Option<&'a Extension>,
}

#[derive(Deserialize)]
struct Refusal {
    error: String,
}

/// Name a refusal in words the interface can translate. The native engine alone knows which
/// description an extended song keeps, so it may find texts too long that the app let pass.
fn refused(reason: &str) -> Error {
    if reason.contains("must fit 4096 characters with their headings") {
        return message("flash_text_too_long");
    }
    message(format!("ACE Music v1 Flash: {reason}"))
}

impl Client {
    /// No proxy and no redirects: a request can never leave this computer.
    pub fn new(port: u16) -> Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .connect_timeout(Duration::from_secs(5))
                .timeout(REQUEST_TIMEOUT)
                .build()?,
            base: format!("http://127.0.0.1:{port}"),
        })
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        timeout: Duration,
    ) -> Result<reqwest::Response> {
        let mut request = self
            .http
            .request(method, format!("{}{path}", self.base))
            .timeout(timeout);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await.map_err(reqwest::Error::without_url)?;
        if response.status().is_success() {
            return Ok(response);
        }
        let status = response.status();
        if status == StatusCode::NOT_FOUND {
            return Err(message("flash_session_missing"));
        }
        let reason = response.json::<Refusal>().await.map_or_else(
            |_| format!("HTTP {}", status.as_u16()),
            |refusal| refusal.error,
        );
        Err(refused(&reason))
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let response = self.send(Method::GET, path, None, REQUEST_TIMEOUT).await?;
        Ok(response.json().await.map_err(reqwest::Error::without_url)?)
    }

    async fn post<T: DeserializeOwned>(&self, path: &str, body: Value) -> Result<T> {
        let response = self
            .send(Method::POST, path, Some(body), REQUEST_TIMEOUT)
            .await?;
        Ok(response.json().await.map_err(reqwest::Error::without_url)?)
    }

    async fn bytes(&self, path: &str, timeout: Duration) -> Result<Vec<u8>> {
        let response = self.send(Method::GET, path, None, timeout).await?;
        let bytes = response
            .bytes()
            .await
            .map_err(reqwest::Error::without_url)?;
        Ok(bytes.into())
    }

    pub async fn identity(&self) -> Result<Identity> {
        self.get("/api/identity").await
    }

    pub async fn launched(&self) -> Result<Launched> {
        self.get("/api/service/config").await
    }

    pub async fn info(&self) -> Result<Info> {
        self.get("/api/info").await
    }

    pub async fn wake(&self) -> Result<Value> {
        self.post("/api/model/wake", json!({})).await
    }

    pub async fn create(&self, request: &Create) -> Result<Session> {
        self.post("/api/sessions", serde_json::to_value(request)?)
            .await
    }

    /// `None` when the service does not know the session.
    pub async fn session(&self, id: &str) -> Result<Option<Session>> {
        match self.get(&format!("/api/sessions/{id}")).await {
            Ok(session) => Ok(Some(session)),
            Err(Error::Message(text)) if text == "flash_session_missing" => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// The newest sessions, which is where an unconfirmed request has to appear.
    pub async fn recent(&self) -> Result<Vec<Listed>> {
        let library: Library = self.get("/api/sessions?sort=newest&offset=0").await?;
        Ok(library.sessions)
    }

    pub async fn events(&self, id: &str, since: u64) -> Result<Events> {
        self.get(&format!(
            "/api/sessions/{id}/events?since={since}&progress=1"
        ))
        .await
    }

    pub async fn control(&self, id: &str, action: Action) -> Result<Session> {
        let action = match action {
            Action::Pause => "pause",
            Action::Resume => "resume",
            Action::Stop => "stop",
        };
        self.post(&format!("/api/sessions/{id}/{action}"), json!({}))
            .await
    }

    pub async fn retake(
        &self,
        id: &str,
        seconds: f64,
        seed: i64,
        extend: Option<&Extension>,
    ) -> Result<Session> {
        let request = Retake {
            seconds,
            seed,
            extend,
        };
        self.post(
            &format!("/api/sessions/{id}/retake"),
            serde_json::to_value(request)?,
        )
        .await
    }

    /// Render the written music of a song again. The session was found on disk, so an engine that
    /// does not know the way there is older than this request.
    pub async fn rerender(&self, id: &str, steps: u64) -> Result<Session> {
        self.post(
            &format!("/api/sessions/{id}/rerender"),
            json!({"steps": steps}),
        )
        .await
        .map_err(|error| match error {
            Error::Message(text) if text == "flash_session_missing" => {
                message("flash_engine_outdated")
            }
            error => error,
        })
    }

    pub async fn delete(&self, id: &str) -> Result<Value> {
        self.post("/api/library", json!({"action": "delete_song", "id": id}))
            .await
    }

    pub async fn pcm(&self, id: &str, start: u64, end: u64) -> Result<Vec<u8>> {
        self.bytes(
            &format!("/api/sessions/{id}/pcm?start={start}&end={end}"),
            REQUEST_TIMEOUT,
        )
        .await
    }

    pub async fn wav(&self, id: &str) -> Result<Vec<u8>> {
        self.bytes(&format!("/api/sessions/{id}/wav"), EXPORT_TIMEOUT)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_events_and_states_are_ignored_instead_of_failing() {
        let page: Events = serde_json::from_value(json!({
            "status": "reticulating",
            "progress": null,
            "events": [
                {"seq": 1, "event": "status", "status": "running", "seed": 1},
                {"seq": 2, "event": "brand_new", "data": [1]},
                {"seq": 3, "event": "audio", "start": 0, "end": 48000, "sample_rate": 48000},
                {"seq": 4, "event": "error", "message": "x"}
            ]
        }))
        .unwrap();
        assert_eq!(page.status, Status::Unknown);
        assert_eq!(page.progress, None);
        assert!(matches!(page.events[1].kind, EventKind::Other));
        assert!(matches!(
            page.events[2].kind,
            EventKind::Audio { end: 48000 }
        ));
        assert!(!page.is_full());

        let page: Events = serde_json::from_value(json!({
            "status": "running",
            "progress": {"event": "generation_progress", "stage": "first_window", "current": 4, "total": null},
            "events": []
        }))
        .unwrap();
        assert_eq!(page.progress.unwrap().stage, Stage::Other);
    }
}
