use super::{FilePin, Profile, RATE};
use crate::error::{message, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Read,
    path::Path,
};

pub(in crate::stems) struct Model {
    pub(super) family: &'static str,
    bottom_channels: u32,
    layout: &'static str,
    signature: &'static str,
}

#[derive(Deserialize)]
struct Header {
    #[serde(rename = "__metadata__")]
    metadata: Metadata,
    #[serde(flatten)]
    tensors: BTreeMap<String, Tensor>,
}

// Stable field and tensor order for the layout digest, independent of JSON key order.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Tensor {
    data_offsets: [u64; 2],
    dtype: String,
    shape: Vec<u64>,
}

#[derive(Deserialize)]
struct Metadata {
    klass: String,
    args: String,
    kwargs: String,
}

impl Model {
    pub(in crate::stems) fn for_profile(profile: &Profile) -> Option<Self> {
        match profile.id {
            "htdemucs" => Some(Self {
                family: "htdemucs",
                signature: "955717e8",
                bottom_channels: 512,
                layout: "909a8762c559248d90639495920a2cc3ca3233fb45e155a443f122242525f10e",
            }),
            "htdemucs-6s" => Some(Self {
                family: "htdemucs_6stems",
                signature: "5c90dfd2",
                bottom_channels: 0,
                layout: "c9128a9266730548ad54c1353d9359121b2503e6124ad136e34947f98c252511",
            }),
            _ => None,
        }
    }

    /// Convert metadata from an already verified single-checkpoint safetensors file.
    pub(in crate::stems) fn configuration(
        &self,
        profile: &Profile,
        weights: &Path,
        verify_layout: bool,
    ) -> Result<Value> {
        let invalid = || message("stem_model_incompatible");
        let mut file = File::open(weights)?;
        let mut size = [0; 8];
        let length = file.metadata()?.len();
        file.read_exact(&mut size).map_err(|_| invalid())?;
        let size = u64::from_le_bytes(size);
        if size == 0 || size > 1024 * 1024 || size > length.saturating_sub(8) {
            return Err(invalid());
        }
        let mut header = vec![0; size as usize];
        file.read_exact(&mut header).map_err(|_| invalid())?;
        let Header { metadata, tensors } =
            serde_json::from_slice(&header).map_err(|_| invalid())?;
        let mut kwargs: Value = serde_json::from_str(&metadata.kwargs).map_err(|_| invalid())?;
        let args: Value = serde_json::from_str(&metadata.args).map_err(|_| invalid())?;
        // A new Hub revision may change values, but must retain the reviewed constructor
        // and the exact names, shapes, types and byte ranges of every tensor.
        let mut expected: Value = serde_json::from_str(include_str!("htdemucs.json"))?;
        expected["sources"] = json!(profile.roles);
        expected["bottom_channels"] = json!(self.bottom_channels);
        // When PyTorch checks a revision, its strict state_dict loader validates the layout.
        // Keep accepting its existing compatible revisions, including other tensor orders.
        if verify_layout {
            let payload = tensors
                .values()
                .map(|t| t.data_offsets[1])
                .max()
                .ok_or_else(invalid)?;
            if format!("{:x}", Sha256::digest(serde_json::to_vec(&tensors)?)) != self.layout
                || length - size - 8 != payload
            {
                return Err(invalid());
            }
        }
        if metadata.klass != "demucs.htdemucs.HTDemucs"
            || args != json!([])
            || kwargs != expected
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

    pub(super) fn stage(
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
            None => self.configuration(profile, weights, true)?,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stems::model;

    #[test]
    fn valid_constructor_metadata_alone_cannot_authorize_unknown_tensors() {
        let root = tempfile::tempdir().unwrap();
        for id in ["htdemucs", "htdemucs-6s"] {
            let profile = model::get(id).unwrap();
            let model = Model::for_profile(profile).unwrap();
            let file = root.path().join(profile.artifact.file);
            let mut kwargs: Value = serde_json::from_str(include_str!("htdemucs.json")).unwrap();
            kwargs["sources"] = json!(profile.roles);
            kwargs["bottom_channels"] = json!(model.bottom_channels);
            let write = |kwargs: &Value| {
                let header = serde_json::to_vec(&json!({
                    "__metadata__":{"klass":"demucs.htdemucs.HTDemucs","args":"[]","kwargs":kwargs.to_string()},
                    "unknown":{"data_offsets":[0,2],"dtype":"F16","shape":[1]}
                })).unwrap();
                let mut bytes = (header.len() as u64).to_le_bytes().to_vec();
                bytes.extend(header);
                bytes.extend([0, 0]);
                fs::write(&file, bytes).unwrap();
            };
            write(&kwargs);
            assert!(model.configuration(profile, &file, false).is_ok());
            assert!(model.configuration(profile, &file, true).is_err());
            kwargs["t_layers"] = json!(6);
            write(&kwargs);
            assert!(model.configuration(profile, &file, false).is_err());
            fs::write(&file, u64::MAX.to_le_bytes()).unwrap();
            assert!(model.configuration(profile, &file, true).is_err());
        }
    }
}
