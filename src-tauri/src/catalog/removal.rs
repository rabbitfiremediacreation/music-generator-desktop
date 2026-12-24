use super::{catalog, Asset, Catalog, ModelTarget, ProviderProfile, Selection};
use crate::{
    admission::profile_for_song,
    db::Database,
    error::{message, Result},
    manifest::lm_file,
    verification::ModelVerifier,
};
use std::{
    collections::HashSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

impl ModelTarget {
    /// Files that can go without damaging another installed model.
    fn removable_files(&self, catalog: &Catalog, root: &Path) -> Result<Vec<String>> {
        match self {
            Self::Vision => Ok(crate::vision::model::manifest()
                .relative_paths()
                .into_iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect()),
            Self::File { file } => {
                if belongs_to_installation(catalog, root, file) {
                    return Err(message("model_remove_use_profile"));
                }
                if *file != crate::titles::manifest().model.file
                    && !catalog.models.iter().any(|asset| &asset.file == file)
                {
                    return Err(message("Unknown model"));
                }
                Ok(vec![file.clone()])
            }
            Self::Profile { selection } => {
                let profile = catalog
                    .profile(selection)
                    .ok_or_else(|| message("Unknown model profile"))?;
                let assets = catalog.required(selection)?;
                let files: Vec<_> = assets
                    .into_iter()
                    .filter(|asset| {
                        !catalog.with_labs().any(|other| {
                            other.selection != profile.selection
                                && other.files.contains(&asset.file)
                                && other.files.iter().any(|file| {
                                    !profile.files.contains(file) && root.join(file).is_file()
                                })
                        })
                    })
                    .map(|asset| asset.file)
                    .collect();
                let unfinished = unfinished_downloads(catalog, profile, &files);
                Ok(files.into_iter().chain(unfinished).collect())
            }
        }
    }
}

/// The other files of every profile that loses one of the `removed` files of `profile`. Such a
/// profile has no finished file of its own, so only partial downloads can exist under these names.
fn unfinished_downloads(
    catalog: &Catalog,
    profile: &ProviderProfile,
    removed: &[String],
) -> HashSet<String> {
    catalog
        .with_labs()
        .filter(|other| other.files.iter().any(|file| removed.contains(file)))
        .flat_map(|other| &other.files)
        .filter(|file| !profile.files.contains(file))
        .cloned()
        .collect()
}

/// Whether `file` is part of a model with several files of which something of its own is left.
/// Files that only remain from models sharing them can go one by one.
fn belongs_to_installation(catalog: &Catalog, root: &Path, file: &String) -> bool {
    let only_in = |files: &[String], candidate: &String| {
        catalog
            .profiles
            .iter()
            .all(|profile| profile.files == files || !profile.files.contains(candidate))
    };
    catalog
        .profiles
        .iter()
        .map(|profile| &profile.files)
        .filter(|files| files.len() > 1 && files.contains(file))
        .any(|files| {
            files.iter().any(|candidate| {
                (candidate == file || root.join(candidate).is_file()) && only_in(files, candidate)
            })
        })
}

/// What `selection` needs on disk. ACE-Step may still lack a language model after a setup without
/// engines. Its other models count all the same, and an unknown name stays an error.
fn assets_in_use(catalog: &Catalog, selection: &Selection) -> Result<Vec<Asset>> {
    if selection.provider != "ace-step" || !selection.language.is_empty() {
        return catalog.required(selection);
    }
    let completed = Selection {
        language: lm_file("0.6B"),
        ..selection.clone()
    };
    let mut assets = catalog.required(&completed)?;
    assets.retain(|asset| asset.role != "language");
    Ok(assets)
}

/// The caller holds the Models permit across validation and deletion.
pub fn remove_installed(
    db: &Database,
    target: &ModelTarget,
    stop_engine: impl FnOnce(),
) -> Result<()> {
    let settings = db.settings()?;
    let catalog = catalog();
    let models_dir = Path::new(&settings.models_dir);
    let files = target.removable_files(&catalog, models_dir)?;
    if matches!(target, ModelTarget::Vision) {
        db.set_vision_enabled(false)?;
        return remove_files(db, models_dir, files, || {});
    }
    let uses_files = |selection: &Selection| -> Result<bool> {
        Ok(assets_in_use(&catalog, selection)?
            .iter()
            .any(|asset| files.contains(&asset.file)))
    };
    if matches!(target, ModelTarget::Profile { selection } if *selection == Selection::from_settings(&settings))
        || uses_files(&Selection::from_settings(&settings))?
    {
        return Err(message("model_remove_active"));
    }
    for params in db.pending_song_params()? {
        let selection = profile_for_song(&settings, &params)?;
        if uses_files(&selection)? {
            return Err(message("model_remove_queued"));
        }
    }
    remove_files(db, models_dir, files, stop_engine)
}

fn remove_files(
    db: &Database,
    models_dir: &Path,
    files: Vec<String>,
    stop_engine: impl FnOnce(),
) -> Result<()> {
    let root = match models_dir.canonicalize() {
        Ok(root) => root,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    let mut paths = Vec::new();
    for file in files {
        for name in [format!("{file}.part"), file] {
            if let Some(path) = removable_file(&root, &name)? {
                paths.push(path);
            }
        }
    }
    if paths.is_empty() {
        return Ok(());
    }
    stop_engine();
    ModelVerifier::open(&db.root).forget(&paths)?;
    for path in paths {
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

fn removable_file(root: &Path, name: &str) -> Result<Option<PathBuf>> {
    let path = root.join(name);
    let metadata = match path.symlink_metadata() {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let parent = path.parent().ok_or_else(|| message("Invalid model path"))?;
    if parent.canonicalize()? != parent || !(metadata.is_file() || metadata.is_symlink()) {
        return Err(message("model_remove_unsafe"));
    }
    Ok(Some(path))
}
