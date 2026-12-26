//! Checks models that are already on disk. Nothing here downloads, activates or deletes a model.
use super::{Catalog, ModelTarget};
use crate::{
    db::Database,
    download::{announce, verification_progress, DownloadProgress},
    error::{message, Result},
    manifest::Model,
    verification::{ModelVerifier, Verification},
};
use std::path::Path;
use tokio_util::sync::CancellationToken;

impl ModelTarget {
    /// Every file the model needs, relative to the models folder. License gates stay in force.
    fn required_files(&self, catalog: &Catalog, root: &Path, data: &Path) -> Result<Vec<Model>> {
        let assets = match self {
            Self::Vision => return vision_files(root),
            Self::File { file } => {
                let title = crate::titles::manifest().model;
                match catalog.models.iter().find(|asset| &asset.file == file) {
                    Some(asset) => vec![asset.clone()],
                    None if *file == title.file => return Ok(vec![title]),
                    None => return Err(message("Unknown model")),
                }
            }
            Self::Profile { selection } => catalog.required(selection)?,
        };
        for asset in &assets {
            crate::flash::consent::ensure(&asset.provider, data)?;
        }
        Ok(assets.iter().map(|asset| asset.download()).collect())
    }
}

fn vision_files(root: &Path) -> Result<Vec<Model>> {
    use crate::vision::model::{manifest, FOLDER};
    let manifest = manifest();
    manifest.check_paths(&root.join(FOLDER))?;
    Ok(manifest
        .files()
        .map(|model| Model {
            file: format!("{FOLDER}/{}", model.file),
            ..model.clone()
        })
        .into())
}

/// Renew the checksum proofs of an installed model. Files that already passed keep their proof
/// after an error or a cancellation, so a retry only reads the rest.
pub async fn verify_installed(
    catalog: &Catalog,
    db: &Database,
    target: &ModelTarget,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<()> {
    let settings = db.settings()?;
    let root = Path::new(&settings.models_dir);
    let models = target.required_files(catalog, root, &db.root)?;
    if let Some(missing) = models
        .iter()
        .find(|model| !root.join(&model.file).is_file())
    {
        return Err(message(format!("model_verify_missing:{}", missing.file)));
    }
    let mut verifier = ModelVerifier::open(&db.root);
    announce(root, &models, &verifier, &progress);
    for model in &models {
        let outcome = verifier
            .verify(
                &root.join(&model.file),
                &model.sha256,
                cancel,
                verification_progress(model, &progress),
            )
            .await?;
        if outcome == Verification::Invalid {
            return Err(message(format!("model_verify_damaged:{}", model.file)));
        }
    }
    Ok(())
}
