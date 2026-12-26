//! Library exports whose destination comes from a native save dialog, never from the webview.
use super::{export_selected, names, sheet::Sheet, ExportSelection};
use crate::{
    audio_export::AudioFormat,
    db::Database,
    error::{message, Result},
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio_util::sync::CancellationToken;

/// What the webview may say about an export: its content, file type and dialog title.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportRequest {
    kind: String,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    folder: Option<String>,
    #[serde(default)]
    format: Option<AudioFormat>,
    /// The content of a `chord_sheet` or `lead_sheet`.
    #[serde(default)]
    sheet: Option<Sheet>,
    extension: String,
    title: String,
}

impl ExportRequest {
    fn selection(&self) -> Result<ExportSelection> {
        match (self.kind.as_str(), &self.sheet) {
            ("chord_sheet", Some(sheet)) => Ok(ExportSelection::ChordSheet(sheet.clone())),
            ("lead_sheet", Some(sheet)) => Ok(ExportSelection::LeadSheet(sheet.clone())),
            _ => ExportSelection::parse(&self.kind, self.format),
        }
    }

    /// Suggest a filename from the library, so versions and folders stay distinguishable.
    fn filename(&self, db: &Database, selection: &ExportSelection) -> Result<String> {
        let name = match (selection, self.id.as_deref()) {
            (ExportSelection::Zip(_), _) => names::folder(db, self.folder.as_deref())?,
            (ExportSelection::ChordSheet(_), Some(id)) => {
                format!("{} - Chords", names::song(&db.song(id)?))
            }
            (ExportSelection::LeadSheet(_), Some(id)) => {
                format!("{} - Lead sheet", names::song(&db.song(id)?))
            }
            (_, Some(id)) => names::song(&db.song(id)?),
            _ => return Err(message("Missing song")),
        };
        Ok(format!("{name}.{}", self.extension))
    }
}

/// The save dialog the backend is about to show.
#[derive(Debug, PartialEq, Eq)]
pub struct SaveDialog {
    pub title: String,
    pub default_path: PathBuf,
    pub extension: Option<String>,
}

impl SaveDialog {
    /// Suggest the requested filename in the last export directory, or in `fallback`.
    fn new(db: &Database, title: String, filename: &str, fallback: &Path) -> Result<Self> {
        let default_path = db.export_default_path(filename, fallback)?;
        let extension = default_path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_owned);
        Ok(Self {
            title,
            default_path,
            extension,
        })
    }

    /// Block on the native save dialog of the main window; `None` means cancelled.
    pub(crate) fn show(self, app: &tauri::AppHandle) -> Option<PathBuf> {
        use tauri::Manager;
        use tauri_plugin_dialog::DialogExt;
        let mut dialog = app.dialog().file().set_title(self.title);
        if let Some(directory) = self.default_path.parent() {
            dialog = dialog.set_directory(directory);
        }
        if let Some(name) = self.default_path.file_name() {
            dialog = dialog.set_file_name(name.to_string_lossy());
        }
        if let Some(extension) = &self.extension {
            dialog = dialog.add_filter(extension.to_uppercase(), &[extension.as_str()]);
        }
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        dialog.blocking_save_file()?.into_path().ok()
    }
}

/// Export to the destination returned by `choose`; `false` means the user cancelled the dialog.
pub async fn export_with_dialog(
    db: Arc<Database>,
    resources: PathBuf,
    request: ExportRequest,
    fallback: &Path,
    cancel: CancellationToken,
    choose: impl FnOnce(SaveDialog) -> Option<PathBuf> + Send + 'static,
) -> Result<bool> {
    let selection = request.selection()?;
    let filename = request.filename(&db, &selection)?;
    let dialog = SaveDialog::new(&db, request.title, &filename, fallback)?;
    let chosen = tauri::async_runtime::spawn_blocking(move || choose(dialog))
        .await
        .map_err(|_| message("dialog_failed"))?;
    let Some(destination) = chosen else {
        return Ok(false);
    };
    export_selected(
        db,
        resources,
        selection,
        request.id,
        request.folder,
        destination,
        cancel,
    )
    .await?;
    Ok(true)
}
