use super::Selection;
use serde::Deserialize;

/// One row of the installed models, as the interface addresses it.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ModelTarget {
    Vision,
    File { file: String },
    Profile { selection: Selection },
}
