//! What has to be downloaded before the first conversion with a kind of voice.
use super::{base, library::Kind, singer};
use crate::{
    download::{self, DownloadProgress},
    error::{Error, Result},
    manifest::Model,
    state::AppState,
    stems::{engine, native},
    verification::ModelVerifier,
};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

#[derive(Serialize)]
pub struct ModelStatus {
    installed: bool,
    installing: bool,
    bytes: u64,
}

/// A verified copy of the model where the engine may read it, and its description.
pub(super) struct Staged {
    pub model: PathBuf,
    pub description: PathBuf,
}

pub(super) fn model(kind: Kind) -> Model {
    match kind {
        Kind::Recording => singer::model(),
        Kind::Rvc => base::model(),
    }
}

/// Key of the model among the transfers that `stem_pause_transfer` can stop.
pub(super) fn transfer(kind: Kind) -> String {
    model(kind).kind
}

fn path(state: &AppState, model: &Model) -> Result<PathBuf> {
    Ok(Path::new(&state.db.settings()?.models_dir).join(&model.file))
}

pub(super) fn installed(state: &AppState, kind: Kind) -> Result<bool> {
    let model = model(kind);
    Ok(ModelVerifier::open(&state.db.root).is_verified(&path(state, &model)?, &model.sha256))
}

pub(super) fn status(state: &AppState, kind: Kind) -> Result<ModelStatus> {
    Ok(ModelStatus {
        installed: installed(state, kind)?,
        installing: state.runtime.is_transferring("stems", &transfer(kind)),
        bytes: model(kind).estimated_bytes,
    })
}

/// Download the model, or only verify it if the file already exists.
pub(super) async fn install(
    state: &AppState,
    kind: Kind,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<()> {
    let model = model(kind);
    let mut verifier = ModelVerifier::open(&state.db.root);
    let path = path(state, &model)?;
    if path.exists() {
        match download::verify_model(&path, &model, &mut verifier, cancel, &progress).await {
            Ok(()) => return Ok(()),
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(_) => std::fs::remove_file(&path)?,
        }
    }
    let client = download::client()?;
    let request = |url| crate::hugging_face_token::get(&client, url, &state.db.root);
    let root = PathBuf::from(state.db.settings()?.models_dir);
    match kind {
        Kind::Recording => {
            let bytes = Some(model.estimated_bytes);
            let request = || request(singer::URL);
            download::fetch(
                request,
                bytes,
                &root,
                &model,
                &mut verifier,
                cancel,
                progress,
            )
            .await
        }
        Kind::Rvc => {
            let prefix = base::prefix();
            let request = || request(base::URL);
            download::fetch_excerpt(
                request,
                base::excerpt(&prefix),
                &root,
                &model,
                &mut verifier,
                cancel,
                progress,
            )
            .await
        }
    }
    .map(drop)
}

/// Copy the model into `folder`, which the engine may read.
pub(super) async fn stage(
    state: &AppState,
    kind: Kind,
    launcher: &Path,
    folder: &Path,
    cancel: &CancellationToken,
) -> Result<Staged> {
    let model = model(kind);
    download::ensure_space(folder, model.estimated_bytes)?;
    let source = path(state, &model)?;
    let copy = folder.join(source.file_name().expect("model file name"));
    engine::copy_verified_asset(&source, &copy, &model.sha256, cancel).await?;
    let description = native::spec(launcher, kind.family());
    Ok(match kind {
        Kind::Recording => Staged {
            model: copy,
            description,
        },
        Kind::Rvc => Staged {
            model: folder.into(),
            description: base::describe(&description, folder)?,
        },
    })
}

#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
pub(super) mod tests {
    use super::*;

    /// Put a small file into the place of the model and mark it as verified.
    pub(in crate::stems::voice) fn install(state: &AppState, kind: Kind) {
        let model = model(kind);
        let path = path(state, &model).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"model fixture").unwrap();
        crate::verification::mark_for_test(&state.db.root, &[(path, model.sha256)]);
    }

    /// Provide the real file and verify it like after a download.
    pub(in crate::stems::voice) async fn install_real(state: &AppState, kind: Kind, file: &Path) {
        let path = path(state, &model(kind)).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::copy(file, path).unwrap();
        super::install(state, kind, &CancellationToken::new(), |_| {})
            .await
            .unwrap();
    }
}
