//! The models every voice needs: HuBERT for the speech features and RMVPE for the pitch.
//!
//! They are only published inside a file that also holds voices of unknown origin. The app
//! downloads just the byte range of the two models and puts its own header in front, so these
//! voices never reach the computer. `scripts/desktop/rvc-base-header.py` creates the header.
use crate::{
    download::{self, DownloadProgress, Excerpt},
    error::{Error, Result},
    manifest::Model,
    state::AppState,
    stems::{engine, model::MODEL_FOLDER},
    verification::ModelVerifier,
};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

const URL: &str = "https://huggingface.co/audio-cpp/audio.cpp-gguf/resolve/b0cc520b36ebcf0434a97184224a670677379895/RVC-GGUF/rvc-f16.gguf";
const HEADER: &str = include_str!("../../../../models/rvc-base.header.json");
const FILE: &str = "rvc-base.safetensors";
const FIRST_BYTE: u64 = 445_757_472;
const BLOCK_BYTES: u64 = 370_344_736;
const SHA256: &str = "873f027a8545e3a61eff43527bf004c148c157345b7a380263b97ddff88af3eb";

/// Length field and header of the safetensors file that the byte range completes.
fn prefix() -> Vec<u8> {
    let mut prefix = (HEADER.len() as u64).to_le_bytes().to_vec();
    prefix.extend_from_slice(HEADER.as_bytes());
    prefix
}

fn model() -> Model {
    Model {
        file: format!("{MODEL_FOLDER}/rvc-base/{FILE}"),
        estimated_bytes: prefix().len() as u64 + BLOCK_BYTES,
        sha256: SHA256.into(),
        kind: "rvc-base".into(),
    }
}

pub(super) fn bytes() -> u64 {
    model().estimated_bytes
}

fn path(state: &AppState) -> Result<PathBuf> {
    Ok(Path::new(&state.db.settings()?.models_dir).join(model().file))
}

pub(super) fn installed(state: &AppState) -> Result<bool> {
    Ok(ModelVerifier::open(&state.db.root).is_verified(&path(state)?, SHA256))
}

pub(super) async fn install(
    state: &AppState,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<()> {
    let model = model();
    let mut verifier = ModelVerifier::open(&state.db.root);
    let path = path(state)?;
    if path.exists() {
        match download::verify_model(&path, &model, &mut verifier, cancel, &progress).await {
            Ok(()) => return Ok(()),
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(_) => std::fs::remove_file(&path)?,
        }
    }
    let client = download::client()?;
    download::fetch_excerpt(
        || crate::hugging_face_token::get(&client, URL, &state.db.root),
        Excerpt {
            prefix: &prefix(),
            first: FIRST_BYTE,
        },
        Path::new(&state.db.settings()?.models_dir),
        &model,
        &mut verifier,
        cancel,
        progress,
    )
    .await
    .map(drop)
}

/// Copy the models to where the engine may read them, together with a matching description.
pub(super) async fn stage(
    state: &AppState,
    description: &Path,
    folder: &Path,
    cancel: &CancellationToken,
) -> Result<PathBuf> {
    download::ensure_space(folder, bytes())?;
    engine::copy_verified_asset(&path(state)?, &folder.join(FILE), SHA256, cancel).await?;
    let mut specification = serde_json::from_slice(&std::fs::read(description)?)?;
    without_packaged_voices(&mut specification);
    let target = folder.join("rvc.json");
    std::fs::write(&target, serde_json::to_vec(&specification)?)?;
    Ok(target)
}

/// The engine insists on its four packaged voices. Fill their places with unused model data.
fn without_packaged_voices(specification: &mut Value) {
    let source = format!("model:{FILE}");
    let part = |prefix: &str| json!({"source": source, "prefix": prefix});
    let mut files = json!({});
    let mut tensors = json!({
        "support_hubert_base": part("support_hubert_base"),
        "support_rmvpe": part("support_rmvpe"),
    });
    for voice in [
        "voice_v1_chocola",
        "voice_v1_fraise",
        "voice_v2_default",
        "voice_v2_manthos",
    ] {
        files[format!("{voice}_index")] = json!(source);
        for tensor in ["checkpoint", "index_vectors"] {
            tensors[format!("{voice}_{tensor}")] = part("voice_slot");
        }
    }
    specification["sources"] = json!([{
        "format": "safetensors", "roots": {"model": "."}, "files": files, "tensors": tensors,
    }]);
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Put a small file into the place of the base model and mark it as verified.
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub(in crate::stems::voice) fn install(state: &AppState) {
        let path = path(state).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"base model fixture").unwrap();
        crate::verification::mark_for_test(&state.db.root, &[(path, SHA256.into())]);
    }

    /// Provide the real file and verify it like after a download.
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub(in crate::stems::voice) async fn install_real(state: &AppState, file: &Path) {
        let path = path(state).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::copy(file, path).unwrap();
        super::install(state, &CancellationToken::new(), |_| {})
            .await
            .unwrap();
    }

    #[test]
    fn header_describes_exactly_the_downloaded_block() {
        let header: serde_json::Map<String, Value> = serde_json::from_str(HEADER).unwrap();
        let end = header
            .iter()
            .filter(|(name, _)| *name != "__metadata__")
            .map(|(_, tensor)| tensor["data_offsets"][1].as_u64().unwrap())
            .max();
        assert!(end.unwrap() <= BLOCK_BYTES);
        assert_eq!(model().estimated_bytes, 370_469_240);
        assert_eq!(HEADER.len() % 8, 0);
        assert!(header.keys().all(|name| {
            [
                "support_hubert_base",
                "support_rmvpe",
                "voice_slot",
                "__metadata__",
            ]
            .iter()
            .any(|known| name.starts_with(known))
        }));
    }

    #[test]
    fn description_only_refers_to_the_downloaded_file() {
        let mut specification = json!({"family": "rvc", "sources": [{"format": "gguf"}]});
        without_packaged_voices(&mut specification);
        assert_eq!(specification["family"], "rvc");
        let sources = specification["sources"].as_array().unwrap();
        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0]["tensors"].as_object().unwrap().len(), 10);
        assert_eq!(sources[0]["files"].as_object().unwrap().len(), 4);
    }
}
