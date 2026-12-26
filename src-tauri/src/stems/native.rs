use super::{
    engine,
    model::{FilePin, Profile, RATE},
};
use crate::{
    error::{message, Result},
    state::AppState,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

const LAUNCHER: &str = "engine/providers/audio.cpp/audiocpp_cli";
const PIN: &str = include_str!("../../../models/audio-cpp-runtime.json");

pub(super) fn version() -> String {
    let pin: Value = serde_json::from_str(PIN).expect("audio.cpp runtime pin");
    pin["version"].as_str().expect("audio.cpp version").into()
}

pub(super) fn launcher(state: &AppState) -> PathBuf {
    let entry = Path::new(LAUNCHER).with_extension(std::env::consts::EXE_EXTENSION);
    crate::engine_packages::resources_for(&state.resources, &state.db.root, &entry).join(entry)
}

pub(super) fn available(state: &AppState) -> bool {
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return false;
    }
    provides(state, &["htdemucs", "htdemucs_6stems"])
}

/// Whether the installed audio.cpp package was built with these model families.
pub(super) fn provides(state: &AppState, families: &[&str]) -> bool {
    let launcher = launcher(state);
    launcher.is_file()
        && families
            .iter()
            .all(|family| spec(&launcher, family).is_file())
}

pub(super) fn spec(launcher: &Path, family: &str) -> PathBuf {
    launcher
        .with_file_name("model_specs")
        .join(format!("{family}.json"))
}

pub(super) struct Model {
    family: &'static str,
    signature: &'static str,
}

#[derive(Deserialize)]
struct Header {
    #[serde(rename = "__metadata__")]
    metadata: Metadata,
}

#[derive(Deserialize)]
struct Metadata {
    klass: String,
    args: String,
    kwargs: String,
}

impl Model {
    pub(super) fn for_profile(profile: &Profile) -> Option<Self> {
        let (family, signature) = match profile.id {
            "htdemucs" => ("htdemucs", "955717e8"),
            "htdemucs-6s" => ("htdemucs_6stems", "5c90dfd2"),
            _ => return None,
        };
        Some(Self { family, signature })
    }

    /// Convert metadata from an already verified single-checkpoint safetensors file.
    pub(super) fn configuration(&self, profile: &Profile, weights: &Path) -> Result<Value> {
        let invalid = || message("stem_model_incompatible");
        let mut file = File::open(weights)?;
        let mut size = [0; 8];
        file.read_exact(&mut size)?;
        let size = u64::from_le_bytes(size);
        if size == 0 || size > 1024 * 1024 || size > file.metadata()?.len().saturating_sub(8) {
            return Err(invalid());
        }
        let mut header = vec![0; size as usize];
        file.read_exact(&mut header)?;
        let Header { metadata } = serde_json::from_slice(&header).map_err(|_| invalid())?;
        let mut kwargs: Value = serde_json::from_str(&metadata.kwargs).map_err(|_| invalid())?;
        let args: Value = serde_json::from_str(&metadata.args).map_err(|_| invalid())?;
        if metadata.klass != "demucs.htdemucs.HTDemucs"
            || args != json!([])
            || kwargs["sources"] != json!(profile.roles)
            || kwargs["samplerate"] != RATE
            || kwargs["audio_channels"] != 2
            || kwargs["segment"] != json!({"_type":"fraction","numerator":39,"denominator":5})
            || weights.file_stem().and_then(|name| name.to_str()) != Some(self.signature)
        {
            return Err(invalid());
        }
        kwargs["segment"] = json!(7.8);
        Ok(json!({
            "model_type": "demucs",
            "class_name": "HTDemucs",
            "signature": self.signature,
            "checkpoint_file": weights.file_name().and_then(|name| name.to_str()),
            "sources": profile.roles,
            "samplerate": RATE,
            "audio_channels": 2,
            "segment": 7.8,
            "args": args,
            "kwargs": kwargs,
        }))
    }

    fn stage(
        &self,
        profile: &Profile,
        weights: &Path,
        artifact: &FilePin,
        root: &Path,
    ) -> Result<()> {
        let submodel = root.join(self.signature);
        fs::create_dir_all(&submodel)?;
        let configuration = match &artifact.native_config {
            Some(configuration) => configuration.clone(),
            None => self.configuration(profile, weights)?,
        };
        let manifest = json!({
            "model_type": "demucs_single",
            "name": self.family,
            "model": {"signature": self.signature, "output_dir": self.signature},
        });
        fs::write(root.join("manifest.json"), serde_json::to_vec(&manifest)?)?;
        fs::write(
            submodel.join("config.json"),
            serde_json::to_vec(&configuration)?,
        )?;
        fs::hard_link(weights, submodel.join("model.safetensors"))?;
        Ok(())
    }
}

pub(super) struct Separation<'a> {
    pub profile: &'a Profile,
    pub weights: &'a Path,
    pub artifact: &'a FilePin,
    pub config: &'a Path,
    pub staging: &'a Path,
}

impl Separation<'_> {
    pub(super) async fn run(
        &self,
        state: &AppState,
        cancel: &CancellationToken,
        timeout: Duration,
        phase: &impl Fn(&str),
    ) -> Result<()> {
        let model = Model::for_profile(self.profile).ok_or_else(|| message("stem_parameters"))?;
        let attempt = tempfile::tempdir_in(self.staging)?;
        let work = attempt.path();
        let model_dir = work.join("model");
        model.stage(self.profile, self.weights, self.artifact, &model_dir)?;
        let adapter_args = [self.config.as_os_str().into(), work.as_os_str().into()];

        phase("preparing");
        let deadline = tokio::time::Instant::now() + timeout;
        let remaining = || deadline.saturating_duration_since(tokio::time::Instant::now());
        engine::execute(
            state,
            "prepare-native",
            &adapter_args,
            cancel,
            remaining(),
            |_| {},
            "stem_engine_failed",
        )
        .await?;

        let launcher = launcher(state);
        let model_spec = spec(&launcher, model.family);
        let input = work.join("input.wav");
        let args = [
            OsString::from("--task"),
            "sep".into(),
            "--family".into(),
            model.family.into(),
            "--model".into(),
            model_dir.into_os_string(),
            "--model-spec-override".into(),
            model_spec.into_os_string(),
            "--backend".into(),
            "metal".into(),
            "--audio".into(),
            input.into_os_string(),
            "--out-dir".into(),
            work.as_os_str().into(),
            "--log".into(),
        ];
        engine::execute_native(
            state,
            &launcher,
            &args,
            cancel,
            remaining(),
            |value| {
                if let Some(stage @ ("loading" | "separating" | "validating")) =
                    value["phase"].as_str()
                {
                    phase(stage);
                }
            },
            "stem_engine_failed",
        )
        .await?;
        phase("validating");
        engine::execute(
            state,
            "finish-native",
            &adapter_args,
            cancel,
            remaining(),
            |_| {},
            "stem_output_invalid",
        )
        .await
    }
}
