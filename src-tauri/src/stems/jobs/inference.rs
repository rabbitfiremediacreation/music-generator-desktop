use crate::types::StemEngine;
use serde::{Deserialize, Serialize};

/// Optional overrides keep saved requests compatible with the original CPU adapter.
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Inference {
    pub shifts: u8,
    pub segment: Option<f64>,
    pub no_split: bool,
    pub transition_power: Option<f64>,
    pub num_workers: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backend: Option<Backend>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<StemEngine>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Backend {
    Cpu,
    Mps,
    Cuda,
}

impl Inference {
    pub(super) fn window_frames(&self) -> u64 {
        let rate = u64::from(super::model::RATE);
        let shift_padding = if self.shifts > 0 { rate / 2 } else { 0 };
        rate * 39 / 5 - shift_padding
    }

    pub(super) fn fits_window(&self, frames: u64) -> bool {
        !self.no_split || frames <= self.window_frames()
    }

    pub(super) fn valid(&self) -> bool {
        self.shifts <= 10
            && self.num_workers <= 4
            && self.segment.is_none_or(|s| (1.0..=7.8).contains(&s))
            && self
                .transition_power
                .is_none_or(|p| (1.0..=4.0).contains(&p))
            && (!self.no_split || self.segment.is_none())
    }

    pub(super) fn default_chunking(&self) -> bool {
        self.shifts == 0
            && self.segment.is_none()
            && !self.no_split
            && self.transition_power.is_none_or(|power| power == 1.0)
            && self.num_workers == 0
    }
}

pub(super) fn supported_output(role: &str, native: &[&str], vocal: &str) -> bool {
    native.contains(&role)
        || matches!(role, "instrumental" | "residual")
        || role
            .strip_prefix("no_")
            .is_some_and(|source| source != vocal && native.contains(&source))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_window_reserves_shift_padding_at_the_native_rate() {
        let mut options = Inference {
            no_split: true,
            ..Default::default()
        };
        assert!(options.fits_window(343_980));
        assert!(!options.fits_window(343_981));
        options.shifts = 2;
        assert!(options.fits_window(321_930));
        assert!(!options.fits_window(321_931));
        options.segment = Some(7.0);
        assert!(!options.valid());
    }

    #[test]
    fn complements_follow_the_selected_checkpoint() {
        let four = crate::stems::model::get("htdemucs").unwrap().roles;
        let six = crate::stems::model::get("htdemucs-6s").unwrap().roles;
        assert!(supported_output("residual", four, "vocals"));
        assert!(supported_output("instrumental", four, "vocals"));
        assert!(!supported_output("piano", four, "vocals"));
        assert!(!supported_output("no_piano", four, "vocals"));
        assert!(supported_output("no_piano", six, "vocals"));
        assert!(!supported_output("no_residual", six, "vocals"));
    }
}

#[cfg(test)]
mod routing {
    use super::super::{
        select_engine,
        Origin::{New, Saved},
        Request,
    };
    use crate::types::StemEngine::{AudioCpp, Pytorch};
    use serde_json::json;

    #[test]
    fn only_a_standard_request_can_use_audio_cpp_without_pytorch() {
        let request = json!({
            "source_id":"take","pin":crate::stems::model::get("htdemucs").unwrap().pin(),
            "name":"Test","start":0,"quality":"standard","overlap":0.25,"outputs":["vocals"]
        });
        let standard: Request = serde_json::from_value(request.clone()).unwrap();
        assert_eq!(
            select_engine(&standard, Pytorch, true, false, New).unwrap(),
            AudioCpp
        );
        assert_eq!(
            select_engine(&standard, Pytorch, true, true, New).unwrap(),
            Pytorch
        );
        assert_eq!(
            select_engine(&standard, AudioCpp, false, true, New).unwrap(),
            Pytorch
        );
        assert_eq!(
            select_engine(&standard, AudioCpp, true, true, New).unwrap(),
            AudioCpp
        );
        for (key, value) in [
            ("quality", json!("fast")),
            ("overlap", json!(0.3)),
            ("shifts", json!(1)),
            ("segment", json!(6)),
            ("no_split", json!(true)),
            ("transition_power", json!(2)),
            ("num_workers", json!(1)),
            ("backend", json!("cpu")),
            ("engine", json!("pytorch")),
        ] {
            let mut custom = request.clone();
            custom[key] = value;
            let custom: Request = serde_json::from_value(custom).unwrap();
            assert_eq!(
                select_engine(&custom, AudioCpp, true, false, New)
                    .unwrap_err()
                    .to_string(),
                "stem_native_standard_only",
                "{key}"
            );
            assert_eq!(
                select_engine(&custom, AudioCpp, true, true, New).unwrap(),
                Pytorch
            );
        }
        let mut explicit = standard;
        explicit.inference.engine = Some(AudioCpp);
        assert!(select_engine(&explicit, Pytorch, false, true, New).is_err());
        assert_eq!(
            select_engine(&explicit, Pytorch, false, true, Saved).unwrap(),
            Pytorch
        );
        assert_eq!(
            select_engine(&explicit, Pytorch, true, true, Saved).unwrap(),
            AudioCpp
        );
        explicit.inference.shifts = 1;
        assert_eq!(
            select_engine(&explicit, Pytorch, true, true, Saved).unwrap(),
            Pytorch
        );
        assert!(select_engine(&explicit, Pytorch, true, true, New).is_err());
    }
}
