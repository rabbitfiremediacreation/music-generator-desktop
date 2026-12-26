//! A checked request with everything its model needs, before it is stored as a job.
use super::Database;
use crate::{
    catalog::{GenerationCapabilities, GenerationProfile, Selection},
    error::{message, Result},
    flash::{DitPrecision, DIT_PRECISION},
    remix_origin::score,
    types::GenerateRequest,
};
use serde_json::{json, Value};
use std::path::Path;

pub(crate) struct Prepared {
    pub selection: Selection,
    pub capabilities: GenerationCapabilities,
    pub caption: String,
    pub lyrics: Option<String>,
    pub params: Value,
}

impl Prepared {
    /// A seed the model accepts.
    pub fn random_seed(&self) -> i64 {
        let range = self
            .capabilities
            .max_seed
            .map_or(i32::MAX as u128, |maximum| u128::from(maximum) + 1);
        (uuid::Uuid::new_v4().as_u128() % range) as i64
    }

    pub fn set_seed(&mut self, seed: i64) -> Result<()> {
        self.params["seed"] = json!(seed);
        crate::inference_options::store_effective(&self.selection, &mut self.params)
    }
}

impl Database {
    /// Check a request and complete its parameters. Only the seed is still open.
    pub(crate) fn prepare(
        &self,
        req: &GenerateRequest,
        profile: Option<&GenerationProfile>,
    ) -> Result<Prepared> {
        let selection = self.request_selection(req)?;
        if req.remix.is_some() && selection.provider != "ace-step" {
            return Err(message("remix_ace_required"));
        }
        let capabilities = crate::labs::sound_effects::capabilities(&self.settings()?, &selection)?;
        let caption = crate::model_conditioning::caption(req, &selection.provider);
        let model_input = crate::model_conditioning::runner_input(req, &selection, &caption);
        let duration =
            crate::generation_limits::validate_effective_request(req, &capabilities, &model_input)?;
        if let Some(reference) = &req.reference_audio {
            crate::reference_audio::resolve(&self.root, reference)?;
        }
        if req.inference_steps > crate::generation_limits::MAX_INFERENCE_STEPS
            || req.bpm > 300
            || req.seed.checked_add(req.variants as i64).is_none()
            || req
                .lm_temperature
                .is_some_and(|n| !n.is_finite() || !(0.0..=3.0).contains(&n))
        {
            return Err(message("Invalid generation parameters"));
        }
        if model_input.is_empty() {
            return Err(message("Please enter a prompt or style"));
        }
        let lyrics = if !capabilities.output_kind.is_audio() {
            None
        } else if req.instrumental && capabilities.lyrics {
            Some("[Instrumental]".to_owned())
        } else {
            Some(req.lyrics.trim().to_owned())
        };
        let mut params = serde_json::to_value(req)?;
        if let Some(requested) = &req.lora {
            let settings = self.settings()?;
            let adapter = crate::lora::store(
                &self.root,
                Path::new(&settings.models_dir),
                &selection,
                &mut params,
                requested,
            )?;
            if adapter.is_candidate() {
                return Err(message("lora_missing"));
            }
        } else if params["ace"]["adapter"]
            .as_str()
            .is_some_and(|adapter| !adapter.trim().is_empty())
        {
            return Err(message("lora_missing"));
        }
        if let Some(requested) = &req.yue2_nar_lora {
            let settings = self.settings()?;
            crate::lora::store_nar(
                &self.root,
                Path::new(&settings.models_dir),
                &selection,
                &mut params,
                requested,
            )?;
        }
        params["duration"] = json!(duration);
        if let Some(profile) = profile {
            params["generation_profile"] = serde_json::to_value(profile)?;
        }
        if capabilities.advanced {
            params["inference_steps"] = json!(crate::generation_limits::effective_steps(
                Some(u64::from(req.inference_steps)),
                &selection.synthesis,
            ));
            params["use_cot_caption"] = json!(!req.keep_caption);
        }
        if let Some(range) = capabilities.step_range() {
            params["inference_steps"] = json!(
                crate::generation_limits::effective_configured_steps(req.inference_steps, range,)
            );
        }
        if let Some(range) = capabilities.cfg_range() {
            params["cfg_scale"] = json!(crate::generation_limits::effective_cfg_scale(
                req.cfg_scale,
                range,
            ));
        }
        let precision = DitPrecision::for_new_song(self, &selection, req.flash.as_ref())?;
        if let Some(precision) = precision {
            params[DIT_PRECISION] = json!(precision);
        }
        params["caption"] = json!(caption);
        params["model_input"] = json!(model_input);
        params["lyrics"] = json!(lyrics.as_deref().unwrap_or_default());
        req.inference_options.validate(&selection, &params)?;
        score::store(&self.lock(), req, &selection.provider, &mut params)?;
        Ok(Prepared {
            selection,
            capabilities,
            caption,
            lyrics,
            params,
        })
    }
}
