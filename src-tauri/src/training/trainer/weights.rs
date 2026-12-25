//! The weights a trainer needs are files of the model catalog, like those for songs.
use super::Trainer;
use crate::{
    catalog::{self, Asset},
    download::DownloadProgress,
    error::Result,
    state::AppState,
    verification::ModelVerifier,
};
use std::path::Path;
use tokio_util::sync::CancellationToken;

fn assets(trainer: &Trainer) -> Vec<Asset> {
    let models = catalog::catalog().models.into_iter();
    models
        .filter(|model| {
            model.provider == trainer.provider && trainer.weights.contains(&model.file.as_str())
        })
        .collect()
}

/// The files without a proof of their checksum. The proof comes from the download or the check of
/// an imported file, so nothing is hashed here.
pub(super) fn missing(data: &Path, models: &Path, trainer: &Trainer) -> Vec<Asset> {
    let verifier = ModelVerifier::open(data);
    let mut assets = assets(trainer);
    assets.retain(|model| !verifier.is_verified(&models.join(&model.file), &model.sha256));
    assets
}

/// Get the missing files with the download of the models. The model in use stays the same.
pub(in crate::training) async fn download(
    state: &AppState,
    trainer: &Trainer,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress) + Sync,
) -> Result<()> {
    let models = state.db.settings()?.models_dir;
    let models = Path::new(&models);
    let missing = missing(&state.db.root, models, trainer);
    let catalog = catalog::catalog();
    catalog::download_assets(&catalog, &state.db.root, models, missing, cancel, progress).await
}
