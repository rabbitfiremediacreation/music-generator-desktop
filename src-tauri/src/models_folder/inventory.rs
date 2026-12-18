use std::{
    collections::BTreeSet,
    path::{Component, Path, PathBuf},
};

/// Relative paths of the app-managed model files in `root`.
///
/// Foreign files, symbolic links and partial downloads are left out, so a move never
/// touches anything the app did not put into a user-chosen folder.
pub(crate) fn managed_files(root: &Path) -> Vec<PathBuf> {
    let catalog = crate::catalog::catalog();
    let mut files: BTreeSet<PathBuf> = catalog
        .models
        .iter()
        .map(|model| PathBuf::from(&model.file))
        .chain(std::iter::once(PathBuf::from(
            crate::titles::manifest().model.file,
        )))
        .filter(|file| is_relative(file) && is_regular_file(&root.join(file)))
        .collect();
    let vision = crate::vision::model::manifest();
    if root
        .join(crate::vision::model::FOLDER)
        .symlink_metadata()
        .is_ok_and(|m| m.is_dir())
    {
        files.extend(
            vision
                .relative_paths()
                .into_iter()
                .filter(|file| is_regular_file(&root.join(file))),
        );
    }
    collect(
        root,
        Path::new(crate::stems::model::MODEL_FOLDER),
        &mut files,
    );
    let loras = Path::new(crate::lora::MODEL_FOLDER);
    if root
        .join(loras)
        .symlink_metadata()
        .is_ok_and(|metadata| metadata.is_dir())
    {
        collect(root, loras, &mut files);
    }
    files.into_iter().collect()
}

fn collect(root: &Path, folder: &Path, files: &mut BTreeSet<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root.join(folder)) else {
        return;
    };
    for entry in entries.flatten() {
        let relative = folder.join(entry.file_name());
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            collect(root, &relative, files);
        } else if kind.is_file() && relative.extension().is_none_or(|ext| ext != "part") {
            files.insert(relative);
        }
    }
}

fn is_relative(file: &Path) -> bool {
    file.components()
        .all(|component| matches!(component, Component::Normal(_)))
}

fn is_regular_file(path: &Path) -> bool {
    path.symlink_metadata()
        .is_ok_and(|metadata| metadata.is_file())
}
