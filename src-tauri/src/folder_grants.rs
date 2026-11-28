//! Folders the user confirmed in a native dialog; the webview cannot add entries itself.
use crate::{
    db::Database,
    error::{message, Result},
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Default)]
pub struct FolderGrants(Mutex<HashSet<PathBuf>>);

impl FolderGrants {
    /// Record a folder returned by a native folder dialog for the rest of this session.
    pub fn grant(&self, folder: PathBuf) {
        self.0.lock().unwrap().insert(folder);
    }

    /// Accept a webview-supplied folder only if the user picked it or the app already uses it.
    pub fn ensure(&self, db: &Database, folder: &Path) -> Result<()> {
        let settings = db.settings()?;
        let configured = [
            Path::new(&settings.models_dir),
            Path::new(&settings.songs_dir),
            &db.root.join("models"),
            &db.root.join("songs"),
        ];
        if configured.contains(&folder) || self.0.lock().unwrap().contains(folder) {
            Ok(())
        } else {
            Err(message("path_select"))
        }
    }

    /// Check an optional settings field; an empty field resets to the default folder.
    pub fn ensure_field(&self, db: &Database, field: Option<&str>) -> Result<()> {
        match field {
            Some(folder) if !folder.is_empty() => self.ensure(db, Path::new(folder)),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> (tempfile::TempDir, Database) {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(&root.path().join("data")).unwrap();
        (root, db)
    }

    #[test]
    fn folders_from_the_webview_require_a_native_selection() {
        let (root, db) = library();
        let grants = FolderGrants::default();
        let folder = root.path().join("music");
        assert_eq!(
            grants.ensure(&db, &folder).unwrap_err().to_string(),
            "path_select"
        );
        grants.grant(folder.clone());
        grants.ensure(&db, &folder).unwrap();
    }

    #[test]
    fn a_selection_does_not_cover_related_folders() {
        let (root, db) = library();
        let grants = FolderGrants::default();
        let folder = root.path().join("music");
        grants.grant(folder.clone());
        for related in [
            root.path().to_path_buf(),
            folder.join("private"),
            folder.join(".."),
            folder.join("../other"),
        ] {
            assert!(grants.ensure(&db, &related).is_err(), "{related:?}");
        }
    }

    #[test]
    fn configured_and_default_folders_stay_usable_without_a_new_selection() {
        let (root, db) = library();
        let grants = FolderGrants::default();
        let mut settings = db.settings().unwrap();
        grants.ensure(&db, Path::new(&settings.songs_dir)).unwrap();
        grants.ensure(&db, Path::new(&settings.models_dir)).unwrap();
        settings.songs_dir = root.path().join("library").to_string_lossy().into();
        settings.models_dir = root.path().join("weights").to_string_lossy().into();
        db.save_settings(&settings).unwrap();
        for folder in ["library", "weights"] {
            grants.ensure(&db, &root.path().join(folder)).unwrap();
        }
        for default in ["songs", "models"] {
            grants.ensure(&db, &db.root.join(default)).unwrap();
        }
        assert!(grants.ensure(&db, &db.root).is_err());
        assert!(grants.ensure(&db, &db.root.join("engines")).is_err());
    }

    #[test]
    fn a_folder_field_needs_a_selection_unless_it_is_unchanged_or_reset() {
        let (root, db) = library();
        let grants = FolderGrants::default();
        let typed = root.path().join("typed").to_string_lossy().into_owned();
        grants.ensure_field(&db, None).unwrap();
        grants.ensure_field(&db, Some("")).unwrap();
        assert_eq!(
            grants
                .ensure_field(&db, Some(&typed))
                .unwrap_err()
                .to_string(),
            "path_select"
        );
        grants.grant(PathBuf::from(&typed));
        grants.ensure_field(&db, Some(&typed)).unwrap();
    }
}
