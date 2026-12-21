//! Target curves that people compute from songs. Only the curve and its name are kept, never the
//! songs or where they came from.
pub(crate) mod commands;
pub(crate) mod measure;
pub(crate) mod store;
#[cfg(test)]
mod tests;

use super::curve::{Curve, BODY};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf, sync::Mutex};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

/// The own curve a master aims for. People and agents only name its `id`, the app adds the values
/// it has at that moment.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize, PartialEq)]
#[schemars(deny_unknown_fields)]
pub struct OwnCurve {
    #[schemars(with = "String")]
    pub id: Uuid,
    #[serde(default)]
    #[schemars(skip)]
    pub(super) levels: Curve,
}

impl OwnCurve {
    /// Whether it holds a curve, which a library changed by hand could lack.
    pub(super) fn valid(&self) -> bool {
        self.levels.level(BODY).is_some()
    }
}

/// What the dialog for a new curve needs until the curve is done. It lives only in memory.
#[derive(Default)]
pub(crate) struct Workbench {
    /// The files chosen in the dialog of the system. The interface only learns their keys.
    files: Mutex<HashMap<Uuid, PathBuf>>,
    running: Mutex<Option<CancellationToken>>,
}
