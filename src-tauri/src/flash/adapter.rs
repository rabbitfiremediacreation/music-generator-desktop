//! The LoRA a service is started with and the proof that it computes with it.
use super::api::Applied;
use crate::{
    catalog::Selection,
    error::{message, Result},
};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Adapter {
    pub file: PathBuf,
    pub scale: f64,
    /// Over the weights and their configuration, as both engines compute it.
    pub sha256: String,
}

impl Adapter {
    /// The adapter a stored song names. A missing or changed one is an error.
    pub fn saved(
        data: &Path,
        models: &Path,
        selection: &Selection,
        params: &Value,
    ) -> Result<Option<Self>> {
        let saved = crate::lora::saved(data, models, selection, params)?;
        Ok(saved.map(|(adapter, requested)| Self {
            file: adapter.weights(models),
            scale: requested.scale(),
            sha256: adapter.id().into(),
        }))
    }

    pub fn arguments(&self) -> [String; 4] {
        [
            "--lora".into(),
            self.file.to_string_lossy().into_owned(),
            "--lora-scale".into(),
            self.scale.to_string(),
        ]
    }

    fn is(&self, applied: &Applied) -> bool {
        self.sha256 == applied.sha256 && self.scale as f32 == applied.scale as f32
    }
}

/// A song never renders without its LoRA, and never with one it did not ask for.
pub(super) fn ensure_applied(expected: Option<&Adapter>, applied: Option<&Applied>) -> Result<()> {
    let same = match (expected, applied) {
        (None, None) => true,
        (Some(expected), Some(applied)) => expected.is(applied),
        _ => false,
    };
    same.then_some(())
        .ok_or_else(|| message("flash_lora_failed"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_service_must_report_the_requested_lora_and_strength() {
        let adapter = Adapter {
            file: "/models/loras/ab/adapter_model.safetensors".into(),
            scale: 0.7,
            sha256: "ab".into(),
        };
        let applied = |sha256: &str, scale| Applied {
            sha256: sha256.into(),
            scale,
        };
        assert!(ensure_applied(None, None).is_ok());
        assert!(ensure_applied(Some(&adapter), Some(&applied("ab", 0.7))).is_ok());
        assert!(ensure_applied(Some(&adapter), Some(&applied("ab", f64::from(0.7_f32)))).is_ok());
        for (expected, found) in [
            (Some(&adapter), None),
            (None, Some(applied("ab", 0.7))),
            (Some(&adapter), Some(applied("cd", 0.7))),
            (Some(&adapter), Some(applied("ab", 0.8))),
        ] {
            assert_eq!(
                ensure_applied(expected, found.as_ref())
                    .unwrap_err()
                    .to_string(),
                "flash_lora_failed"
            );
        }
    }
}
