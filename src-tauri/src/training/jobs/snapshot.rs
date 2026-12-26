//! The job's own copy of everything it trains with. Later changes to the dataset leave it alone.
use super::{Folder, Job};
use crate::{
    db::Database,
    error::Result,
    training::{
        dataset::Split,
        export::{write_items, Item, Request as Export},
        options::Options,
        trainer::{Installation, Trainer},
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

/// What a trainer reads. A continued training gets the same file again.
#[derive(Serialize)]
struct Request<'a> {
    base: &'a Path,
    /// The family of the model, for trainers that know several.
    model: &'a str,
    items: Vec<Item>,
    /// Recordings a trainer may measure but not learn from. Not every trainer knows them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    held_out: Vec<Item>,
    #[serde(skip_serializing_if = "str::is_empty")]
    trigger: &'a str,
    work: PathBuf,
    output: PathBuf,
    options: &'a Options,
}

/// Write the clips and then the request, which therefore marks a complete copy. This blocks for
/// as long as the audio takes.
pub(super) fn write(
    db: &Database,
    job: &Job,
    trainer: &Trainer,
    installation: &Installation,
    cancel: &CancellationToken,
) -> Result<()> {
    let folder = Folder::of(&db.root, &job.id);
    super::remove(&folder.audio());
    std::fs::create_dir_all(folder.audio())?;
    let items = |split| {
        let export = Export {
            dataset: &job.dataset_id,
            target: trainer.provider,
            split,
            rate: trainer.rate,
        };
        write_items(db, export, &folder.audio(), cancel)
    };
    let request = Request {
        base: &installation.base,
        model: trainer.family,
        items: items(Split::Train)?,
        held_out: items(Split::HeldOut)?,
        trigger: &db.training_dataset(&job.dataset_id)?.trigger_word,
        work: folder.work(),
        output: folder.output(),
        options: &job.options,
    };
    store(&folder, &request)
}

/// Replace the request as a whole.
fn store(folder: &Folder, request: &impl Serialize) -> Result<()> {
    let mut file = tempfile::NamedTempFile::new_in(&folder.0)?;
    serde_json::to_writer(&mut file, request)?;
    file.as_file().sync_all()?;
    file.persist(folder.request())
        .map_err(|error| error.error)?;
    Ok(())
}

/// Point a request to the weights again after the models folder was moved.
pub(super) fn rebase(folder: &Folder, base: &Path) -> Result<()> {
    let mut request: Value = serde_json::from_slice(&std::fs::read(folder.request())?)?;
    let base = json!(base);
    if request["base"] == base {
        return Ok(());
    }
    request["base"] = base;
    store(folder, &request)
}

pub(super) fn trigger(request: &Path) -> Option<String> {
    let request: Value = serde_json::from_slice(&std::fs::read(request).ok()?).ok()?;
    request["trigger"].as_str().map(str::to_owned)
}

/// The id of the clip at a position in the request, where held out clips follow the trained ones.
/// Its audio file is named after it.
pub(super) fn clip(request: &Path, position: usize) -> Option<String> {
    #[derive(Deserialize)]
    struct Clips {
        items: Vec<Clip>,
        #[serde(default)]
        held_out: Vec<Clip>,
    }
    #[derive(Deserialize)]
    struct Clip {
        audio: PathBuf,
    }
    let clips: Clips = serde_json::from_slice(&std::fs::read(request).ok()?).ok()?;
    let mut clips = clips.items.iter().chain(&clips.held_out);
    let name = clips.nth(position)?.audio.file_stem()?.to_str()?;
    Some(name.into())
}
