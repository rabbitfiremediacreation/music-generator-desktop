//! Which model an adapter file belongs to. Its own declaration decides, and the rules of that
//! model's loader have to agree.
use crate::{
    catalog as models,
    error::{message, Result},
    lora::{
        catalog::ace_family,
        flash,
        gguf_weights::{plain_peft, read_header},
        stable_audio,
        tensors::{self, invalid},
    },
};
use serde_json::Value;
use std::{
    fs::File,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, PartialEq)]
enum Loader {
    Flash,
    StableAudio,
    AceStep,
}

pub(super) struct Base {
    loader: Loader,
    pub family: String,
    pub revision: Option<String>,
}

impl Base {
    /// Read the declarations of an adapter. One without a known name can only be meant for Flash,
    /// whose own rules then decide.
    pub fn of(weights: &Path, config: &Value) -> Result<Self> {
        let (_, _, _, metadata) = read_header(weights)?;
        let native: Value = metadata["lora_config"]
            .as_str()
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();
        let mut declared = [&native["base_model"], &config["base_model_name_or_path"]]
            .into_iter()
            .filter_map(|name| Self::named(name.as_str()?, config));
        let base = declared.next().unwrap_or_else(|| Self {
            loader: Loader::Flash,
            family: crate::flash::PROVIDER.into(),
            revision: None,
        });
        if declared.any(|other| other.family != base.family) {
            return Err(message("lora_ambiguous_base"));
        }
        Ok(base)
    }

    fn named(name: &str, config: &Value) -> Option<Self> {
        if let Some((family, revision)) = stable_audio::published_base(name) {
            return Some(Self {
                loader: Loader::StableAudio,
                family: family.into(),
                revision: revision.map(str::to_owned),
            });
        }
        Some(Self {
            loader: Loader::AceStep,
            family: ace_family(name)?.into(),
            revision: config["revision"].as_str().map(str::to_owned),
        })
    }

    /// The license the adapter inherits from the model, if that license covers derivatives.
    pub fn license(&self) -> Option<String> {
        (self.loader == Loader::StableAudio).then(|| "Stability AI Community License".into())
    }

    /// Refuse files the loader of the model could not read.
    pub fn verify(&self, weights: &Path, config: &Value) -> Result<()> {
        match self.loader {
            Loader::Flash => flash::verify(weights, config),
            Loader::StableAudio => stable_audio::weights(weights, config, &self.family).map(|_| ()),
            Loader::AceStep => {
                let (rank, alpha) = plain_peft(config)?;
                let usable = rank.is_some_and(|rank| (1..=1024).contains(&rank))
                    && alpha.is_some_and(|alpha| alpha > 0.0 && alpha <= 4096.0);
                usable.then_some(()).ok_or_else(invalid)?;
                tensors::read_pairs(weights).map(|_| ())
            }
        }
    }

    /// Compare the sizes with the model itself, if it is installed.
    pub fn ensure_fits(&self, models: &Path, weights: &Path, config: &Value) -> Result<()> {
        let Some(model) = self.installed(models) else {
            return Ok(());
        };
        match self.loader {
            Loader::Flash => Ok(()),
            Loader::StableAudio => stable_audio::weights(weights, config, &self.family)?
                .bind(&File::open(model)?)
                .map(|_| ()),
            Loader::AceStep => tensors::verify_ace_dimensions(weights, &model),
        }
    }

    fn installed(&self, models: &Path) -> Option<PathBuf> {
        let assets = models::catalog().models.into_iter();
        assets
            .filter(|asset| {
                asset.family == self.family
                    && matches!(asset.role.as_str(), "weights" | "synthesis")
                    && asset.file.ends_with(".gguf")
            })
            .map(|asset| models.join(asset.file))
            .find(|file| file.is_file())
    }
}

#[cfg(test)]
mod tests;
