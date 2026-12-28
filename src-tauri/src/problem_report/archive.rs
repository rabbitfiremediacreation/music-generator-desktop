//! Logs and report as one ZIP file on the user's own computer. The app never sends it.
use super::{collect, logs, redactor, Redactor};
use crate::{
    error::{message, Result},
    exports::{SaveDialog, StagedExport},
    state::AppState,
};
use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};
use zip::{write::SimpleFileOptions, ZipWriter};

/// Save the logs where the user chooses in a dialog with this title; `false` means cancelled.
#[tauri::command]
pub(crate) async fn save_problem_logs(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    title: String,
) -> Result<bool> {
    let name = format!(
        "music-generator-logs-{}.zip",
        chrono::Local::now().date_naive()
    );
    let dialog = SaveDialog {
        title,
        default_path: crate::paths::export_fallback(&app)?.join(name),
        extension: Some("zip".into()),
    };
    save(state.inner().clone(), move || dialog.show(&app)).await
}

/// The dialog comes first, because describing the computer can take a while.
async fn save(
    state: Arc<AppState>,
    choose: impl FnOnce() -> Option<PathBuf> + Send + 'static,
) -> Result<bool> {
    let chosen = tauri::async_runtime::spawn_blocking(choose)
        .await
        .map_err(|_| message("dialog_failed"))?;
    let Some(destination) = chosen else {
        return Ok(false);
    };
    let report = collect(state.clone()).await?;
    tauri::async_runtime::spawn_blocking(move || {
        write(&state.db.root, &report, &redactor(&state), &destination)
    })
    .await
    .map_err(|error| message(error.to_string()))??;
    Ok(true)
}

/// Pack the report and every listed log. A log that cannot be read says so in its place.
fn write(root: &Path, report: &str, redactor: &Redactor, destination: &Path) -> Result<()> {
    let staged = StagedExport::new(destination)?;
    let mut archive = ZipWriter::new(File::create(staged.path())?);
    let mut add = |name: &str, content: &str| -> Result<()> {
        archive
            .start_file(name, SimpleFileOptions::default())
            .map_err(|error| message(error.to_string()))?;
        Ok(archive.write_all(redactor.apply(content).as_bytes())?)
    };
    add("report.md", report)?;
    for file in logs::list(root) {
        let content = std::fs::read(root.join("logs").join(&file.name)).map_or_else(
            |error| super::unreadable(error.into()),
            |bytes| String::from_utf8_lossy(&bytes).into_owned(),
        );
        add(&format!("logs/{}", file.name), &content)?;
    }
    archive
        .finish()
        .map_err(|error| message(error.to_string()))?
        .sync_all()?;
    staged.commit(destination)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use std::{collections::BTreeMap, io::Read};

    const TEST_USER: &str = "archive-fixture-user";
    const KEY: &str = "0123456789abcdef0123456789abcdef";

    fn state(root: &Path) -> Arc<AppState> {
        std::fs::create_dir_all(root.join("logs")).unwrap();
        Arc::new(AppState::new(
            Database::open(root).unwrap(),
            root.join("resources"),
        ))
    }

    fn contents(archive: &Path) -> BTreeMap<String, String> {
        let mut archive = zip::ZipArchive::new(File::open(archive).unwrap()).unwrap();
        (0..archive.len())
            .map(|index| {
                let mut file = archive.by_index(index).unwrap();
                let mut content = String::new();
                file.read_to_string(&mut content).unwrap();
                (file.name().unwrap().into_owned(), content)
            })
            .collect()
    }

    #[tokio::test]
    async fn the_archive_holds_report_and_logs_without_keys_and_paths() {
        let root = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        let state = state(root.path());
        let hugging_face = format!("hf_{KEY}");
        crate::hugging_face_token::set(root.path(), Some(&hugging_face)).unwrap();
        let own = "f".repeat(64);
        std::fs::write(root.path().join("mcp-token"), &own).unwrap();
        let log = format!(
            "Download of {root}/models/a.gguf with {hugging_face} failed\n\
             GET /mcp {own} 401, Authorization: Bearer {KEY} refused\n\
             GET https://cdn.example/a?token={KEY}&part=1 failed\n\
             Opened /Users/{TEST_USER}/Music/a.wav\n",
            root = root.path().display()
        );
        for name in ["desktop.log", "labs-report.json", "notes.txt"] {
            std::fs::write(root.path().join("logs").join(name), &log).unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(
            root.path().join("mcp-token"),
            root.path().join("logs/link.log"),
        )
        .unwrap();

        let destination = target.path().join("logs.zip");
        let chosen = destination.clone();
        assert!(save(state, move || Some(chosen)).await.unwrap());

        let files = contents(&destination);
        let names: Vec<_> = files.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            ["logs/desktop.log", "logs/labs-report.json", "report.md"]
        );
        assert!(files["report.md"].contains(env!("CARGO_PKG_VERSION")));
        assert_eq!(
            files["logs/desktop.log"],
            "Download of [models]/a.gguf with [hidden] failed\n\
             GET /mcp [hidden] 401, Authorization: Bearer [hidden] refused\n\
             GET https://cdn.example/a?token=[hidden]&part=1 failed\n\
             Opened /Users/[hidden]/Music/a.wav\n"
        );
        let path = root.path().display().to_string();
        for (name, content) in &files {
            for hidden in [KEY, own.as_str(), path.as_str(), TEST_USER] {
                assert!(!content.contains(hidden), "{hidden} in {name}");
            }
        }
    }

    #[tokio::test]
    async fn a_cancelled_dialog_is_no_error_and_writes_nothing() {
        let root = tempfile::tempdir().unwrap();
        assert!(!save(state(root.path()), || None).await.unwrap());
    }

    #[tokio::test]
    async fn an_older_archive_is_replaced_only_by_a_complete_one() {
        let root = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        let state = state(root.path());
        std::fs::write(root.path().join("logs/desktop.log"), b"\xffbroken\n").unwrap();
        let destination = target.path().join("logs.zip");
        std::fs::write(&destination, "older").unwrap();
        let chosen = destination.clone();
        assert!(save(state, move || Some(chosen)).await.unwrap());
        assert_eq!(
            contents(&destination)["logs/desktop.log"],
            "\u{fffd}broken\n"
        );
        assert_eq!(std::fs::read_dir(target.path()).unwrap().count(), 1);
    }
}
