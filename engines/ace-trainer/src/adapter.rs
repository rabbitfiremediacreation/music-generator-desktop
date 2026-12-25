//! The adapter as the app installs it.
use crate::{base, failure::Result, files};
use serde_json::{Map, Value};
use std::{fs, path::Path};

pub const WEIGHTS: &str = "adapter_model.safetensors";
pub const CONFIG: &str = "adapter_config.json";

/// Move an export of `ace-train` to its place. `ace-train` names a local file as the base, but
/// the app accepts an adapter only with the repository and the revision of the original.
pub fn adopt(export: &Path, folder: &Path) -> Result<()> {
    let config = fs::read(export.join(CONFIG))?;
    let mut config: Map<String, Value> = serde_json::from_slice(&config)?;
    config.insert("base_model_name_or_path".into(), base::REPOSITORY.into());
    config.insert("revision".into(), base::REVISION.into());
    fs::create_dir_all(folder)?;
    files::write_json(&folder.join(CONFIG), &config)?;
    fs::rename(export.join(WEIGHTS), folder.join(WEIGHTS))?;
    Ok(())
}

pub fn is_complete(folder: &Path) -> bool {
    [WEIGHTS, CONFIG]
        .iter()
        .all(|name| folder.join(name).is_file())
}
