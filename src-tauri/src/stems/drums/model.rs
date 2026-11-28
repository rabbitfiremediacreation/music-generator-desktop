use crate::error::{message, Result};
use serde::{Deserialize, Serialize};

pub(crate) const SESSION_VERSION: u32 = 1;
const MAX_HITS: usize = 50_000;
const MAX_NAME: usize = 80;

/// One playable slot of the drum sampler; GM notes keep MIDI round trips stable.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Pad {
    Kick,
    Snare,
    ClosedHat,
    OpenHat,
}

impl Pad {
    #[cfg(test)]
    pub(crate) const ALL: [Pad; 4] = [Pad::Kick, Pad::Snare, Pad::ClosedHat, Pad::OpenHat];

    pub(crate) fn note(self) -> u8 {
        match self {
            Pad::Kick => 36,
            Pad::Snare => 38,
            Pad::ClosedHat => 42,
            Pad::OpenHat => 46,
        }
    }

    /// Accept the common GM aliases a DAW may write for each pad.
    pub(crate) fn from_note(note: u8) -> Option<Pad> {
        match note {
            35 | 36 => Some(Pad::Kick),
            37..=40 => Some(Pad::Snare),
            42 | 44 => Some(Pad::ClosedHat),
            46 => Some(Pad::OpenHat),
            _ => None,
        }
    }

    pub(crate) fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct Hit {
    pub pad: Pad,
    pub frame: u64,
    pub velocity: f32,
}

/// Where a pad takes its audio from: a bundled kit sample or an imported WAV by digest.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SampleRef {
    Builtin(String),
    Custom(String),
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct PadSettings {
    pub sample: SampleRef,
    #[serde(default)]
    pub tune: f32,
    #[serde(default = "full")]
    pub decay: f32,
    #[serde(default)]
    pub gain_db: f32,
    #[serde(default)]
    pub pan: f32,
    #[serde(default = "full")]
    pub velocity: f32,
    #[serde(default)]
    pub choke: bool,
}

fn full() -> f32 {
    1.0
}

impl PadSettings {
    pub(crate) fn new(sample: SampleRef) -> Self {
        Self {
            sample,
            tune: 0.0,
            decay: 1.0,
            gain_db: 0.0,
            pan: 0.0,
            velocity: 1.0,
            choke: false,
        }
    }

    fn valid(&self) -> bool {
        (-24.0..=24.0).contains(&self.tune)
            && (0.05..=1.0).contains(&self.decay)
            && (-48.0..=12.0).contains(&self.gain_db)
            && (-1.0..=1.0).contains(&self.pan)
            && (0.0..=1.0).contains(&self.velocity)
            && valid_sample(&self.sample)
    }
}

fn valid_sample(sample: &SampleRef) -> bool {
    match sample {
        SampleRef::Builtin(name) => super::kit::builtin_sample(name).is_some(),
        SampleRef::Custom(digest) => {
            digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct Kit {
    pub id: String,
    pub name: String,
    pub pads: [PadSettings; 4],
}

impl Kit {
    pub(crate) fn pad(&self, pad: Pad) -> &PadSettings {
        &self.pads[pad.index()]
    }

    pub(crate) fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty()
            || self.name.chars().count() > MAX_NAME
            || !self.pads.iter().all(PadSettings::valid)
        {
            return Err(message("stem_drum_kit_invalid"));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Blend {
    #[default]
    Replace,
    Layer,
}

/// Per-pad detection thresholds from 0 (only obvious hits) to 100 (every faint transient).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct Detection {
    pub sensitivity: [f32; 4],
}

impl Default for Detection {
    fn default() -> Self {
        Self {
            sensitivity: [50.0; 4],
        }
    }
}

impl Detection {
    pub(crate) fn validate(&self) -> Result<()> {
        if !self
            .sensitivity
            .iter()
            .all(|value| (0.0..=100.0).contains(value))
        {
            return Err(message("stem_drum_detection_invalid"));
        }
        Ok(())
    }
}

/// Everything needed to render and later re-edit one resynthesized drum track.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct Session {
    pub version: u32,
    pub source_role: String,
    #[serde(default)]
    pub blend: Blend,
    #[serde(default)]
    pub detection: Detection,
    pub hits: Vec<Hit>,
    pub kit: Kit,
    #[serde(default)]
    pub offset_ms: f32,
    #[serde(default)]
    pub output_db: f32,
}

impl Session {
    /// Check ranges and sort hits so renderers and choke groups can scan forward.
    pub(crate) fn validate(&mut self, frames: u64) -> Result<()> {
        self.kit.validate()?;
        self.detection.validate()?;
        let hits_valid = self.hits.len() <= MAX_HITS
            && self
                .hits
                .iter()
                .all(|hit| hit.frame < frames && (0.0..=1.0).contains(&hit.velocity));
        if self.version != SESSION_VERSION
            || !hits_valid
            || !(-50.0..=50.0).contains(&self.offset_ms)
            || !(-24.0..=12.0).contains(&self.output_db)
        {
            return Err(message("stem_drum_session_invalid"));
        }
        self.hits.sort_by_key(|hit| (hit.frame, hit.pad));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> Session {
        Session {
            version: SESSION_VERSION,
            source_role: "drums".into(),
            blend: Blend::Replace,
            detection: Detection::default(),
            hits: vec![
                Hit {
                    pad: Pad::Snare,
                    frame: 20,
                    velocity: 0.5,
                },
                Hit {
                    pad: Pad::Kick,
                    frame: 10,
                    velocity: 1.0,
                },
            ],
            kit: super::super::kit::builtin_kits().remove(0),
            offset_ms: 0.0,
            output_db: 0.0,
        }
    }

    #[test]
    fn validation_sorts_hits_by_time() {
        let mut session = session();
        session.validate(100).unwrap();
        assert_eq!(session.hits[0].pad, Pad::Kick);
    }

    #[test]
    fn validation_rejects_hits_past_the_project() {
        let mut session = session();
        assert!(session.validate(15).is_err());
    }

    #[test]
    fn validation_rejects_out_of_range_tuning() {
        let mut session = session();
        session.kit.pads[0].tune = 30.0;
        assert!(session.validate(100).is_err());
    }

    #[test]
    fn gm_notes_round_trip() {
        for pad in Pad::ALL {
            assert_eq!(Pad::from_note(pad.note()), Some(pad));
        }
        assert_eq!(Pad::from_note(44), Some(Pad::ClosedHat));
        assert_eq!(Pad::from_note(49), None);
    }

    #[test]
    fn sessions_deserialize_with_defaults() {
        let kit = serde_json::to_value(super::super::kit::builtin_kits().remove(0)).unwrap();
        let json = serde_json::json!({
            "version": 1, "source_role": "drums", "hits": [], "kit": kit,
        });
        let session: Session = serde_json::from_value(json).unwrap();
        assert_eq!(session.blend, Blend::Replace);
        assert_eq!(session.detection, Detection::default());
    }

    /// Mirrors the session shape `frontend/drums.ts` sends, so both sides agree on the wire format.
    #[test]
    fn frontend_sessions_round_trip() {
        let pad = |sample: serde_json::Value| serde_json::json!({ "sample": sample, "tune": -2, "decay": 0.5, "gain_db": -3, "pan": 0.25, "velocity": 0.8, "choke": true });
        let json = serde_json::json!({
            "version": 1, "source_role": "drums", "blend": "layer",
            "detection": { "sensitivity": [40, 50, 60, 70] },
            "hits": [{ "pad": "closed_hat", "frame": 12, "velocity": 0.5 }, { "pad": "open_hat", "frame": 3, "velocity": 1 }],
            "kit": { "id": "builtin-808-punch", "name": "808 Punch", "pads": [
                pad(serde_json::json!({ "builtin": "tr808-fischer/bd5025" })),
                pad(serde_json::json!({ "custom": "a".repeat(64) })),
                pad(serde_json::json!({ "builtin": "tr808-fischer/ch" })),
                pad(serde_json::json!({ "builtin": "tr808-fischer/oh25" })),
            ] },
            "offset_ms": 4, "output_db": -6,
        });
        let mut session: Session = serde_json::from_value(json.clone()).unwrap();
        session.validate(100).unwrap();
        assert_eq!(session.hits[0].pad, Pad::OpenHat);
        assert_eq!(
            session.kit.pads[1].sample,
            SampleRef::Custom("a".repeat(64))
        );
        assert_eq!(
            serde_json::to_value(&session.kit.pads[0].sample).unwrap(),
            json["kit"]["pads"][0]["sample"]
        );
    }
}
