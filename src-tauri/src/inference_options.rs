use crate::{
    catalog::Selection,
    engine::{
        self, ace::AceOptions, audiocraft::MusicGenSampling, heartmula::HeartMuLaOverrides,
        magenta::MagentaOptions, minimax_music3::MiniMaxOptions, mulacover::MulacoverOptions,
        text2midi::Text2midiOptions,
    },
    error::{message, Result},
    labs::{self, acemusic_cpp::AcemusicCppOptions},
    magnet::MagnetOptions,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct StableAudioOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct MimeticOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
}

pub(crate) fn negative_prompt(prompt: Option<&str>) -> Result<Option<&str>> {
    if prompt.is_some_and(|text| text.len() > 8192 || text.contains('\0')) {
        return Err(message(
            "Negative prompts must be at most 8 KiB and cannot contain NUL characters",
        ));
    }
    Ok(prompt.map(str::trim).filter(|text| !text.is_empty()))
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct InferenceOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ace: Option<AceOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heartmula: Option<HeartMuLaOverrides>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stable_audio: Option<StableAudioOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mimetic: Option<MimeticOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimax: Option<MiniMaxOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub magenta: Option<MagentaOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub musicgen: Option<MusicGenSampling>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub magnet: Option<MagnetOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mulacover: Option<MulacoverOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text2midi: Option<Text2midiOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acemusic_cpp: Option<AcemusicCppOptions>,
}

impl InferenceOptions {
    /// Check profile ownership and mode dependencies before a job enters the queue.
    pub(crate) fn validate(&self, selection: &Selection, params: &Value) -> Result<()> {
        let provider = selection.provider.as_str();
        let active = match provider {
            "ace-step" => "ace",
            "stable-audio-3" => "stable_audio",
            "mimetic-a0" => "mimetic",
            "minimax-music3" => "minimax",
            "magenta-realtime-2" => "magenta",
            "audiocraft" if crate::magnet::matches(&selection.synthesis) => "magnet",
            "audiocraft" => "musicgen",
            _ if labs::acemusic_cpp::matches(selection) => "acemusic_cpp",
            _ => provider,
        };
        let supplied = [
            ("ace", self.ace.is_some()),
            ("heartmula", self.heartmula.is_some()),
            ("stable_audio", self.stable_audio.is_some()),
            ("mimetic", self.mimetic.is_some()),
            ("minimax", self.minimax.is_some()),
            ("magenta", self.magenta.is_some()),
            ("musicgen", self.musicgen.is_some()),
            ("magnet", self.magnet.is_some()),
            ("mulacover", self.mulacover.is_some()),
            ("text2midi", self.text2midi.is_some()),
            ("acemusic_cpp", self.acemusic_cpp.is_some()),
        ];
        for (key, present) in supplied {
            if present && key != active {
                return Err(message(format!(
                    "{provider} does not support {key} inference options"
                )));
            }
        }
        match active {
            "ace" => engine::ace::validate_profile_values(&selection.synthesis, params),
            "heartmula" => self
                .heartmula
                .as_ref()
                .map_or(Ok(()), HeartMuLaOverrides::validate),
            "stable_audio" => self
                .stable_audio
                .as_ref()
                .map_or(Ok(()), |options| options.validate(&selection.synthesis)),
            "mimetic" => negative_prompt(
                self.mimetic
                    .as_ref()
                    .and_then(|options| options.negative_prompt.as_deref()),
            )
            .map(|_| ()),
            "minimax" => self
                .minimax
                .as_ref()
                .map_or(Ok(()), MiniMaxOptions::validate),
            "magenta" => self
                .magenta
                .as_ref()
                .map_or(Ok(()), MagentaOptions::validate),
            "musicgen" => engine::audiocraft::validate_musicgen(params),
            "magnet" => self
                .magnet
                .as_ref()
                .map_or(Ok(()), |options| options.validate().map_err(message)),
            "mulacover" => self.mulacover.as_ref().map_or(Ok(()), |options| {
                options.validate(params["reference_audio"].is_string())
            }),
            "text2midi" => self
                .text2midi
                .as_ref()
                .map_or(Ok(()), Text2midiOptions::validate),
            _ => Ok(()),
        }
    }
}

impl StableAudioOptions {
    fn validate(&self, synthesis: &str) -> Result<()> {
        if self
            .sampler_mode
            .as_deref()
            .is_some_and(|mode| !matches!(mode, "pingpong" | "euler"))
        {
            return Err(message(
                "Stable Audio 3 supports pingpong and euler samplers",
            ));
        }
        if synthesis.starts_with("stable-audio-3-small-sfx") && self.apg_scale.is_some() {
            return Err(message("This SFX profile does not support an APG override"));
        }
        if self
            .apg_scale
            .is_some_and(|scale| !(0.0..=20.0).contains(&scale))
        {
            return Err(message("Stable Audio 3 supports APG from 0 to 20"));
        }
        negative_prompt(self.negative_prompt.as_deref()).map(|_| ())
    }
}

/// Fill the defaults of newly enqueued jobs using the same mapping as the adapters.
pub(crate) fn store_effective(selection: &Selection, params: &mut Value) -> Result<()> {
    match selection.provider.as_str() {
        "ace-step" => engine::ace::store_effective_options(&selection.synthesis, params),
        "heartmula" => engine::heartmula::persist_effective_params(params)?,
        "mulacover" => engine::mulacover::persist_effective_params(params)?,
        "stable-audio-3" => {
            let options: StableAudioOptions = serde_json::from_value(
                params
                    .get("stable_audio")
                    .cloned()
                    .unwrap_or_else(|| json!({})),
            )?;
            let sfx = selection.synthesis.starts_with("stable-audio-3-small-sfx");
            params["stable_audio"] = serde_json::to_value(StableAudioOptions {
                sampler_mode: Some(options.sampler_mode.unwrap_or_else(|| "pingpong".into())),
                apg_scale: (!sfx).then_some(options.apg_scale.unwrap_or(1.0)),
                ..options
            })?;
        }
        "audiocraft" if crate::magnet::matches(&selection.synthesis) => {
            crate::magnet::persist_effective(params).map_err(message)?;
        }
        "audiocraft" => engine::audiocraft::persist_musicgen(params)?,
        "magenta-realtime-2" => MagentaOptions::store_effective(params)?,
        "minimax-music3" => MiniMaxOptions::store_effective(params)?,
        "text2midi" => Text2midiOptions::store_effective(params)?,
        _ => {}
    }
    Ok(())
}
