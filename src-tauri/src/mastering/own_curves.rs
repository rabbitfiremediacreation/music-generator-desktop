//! Target curves that people compute from songs. Only the curve and its name are kept, never the
//! songs or where they came from.
pub(crate) mod commands;
pub(crate) mod measure;
pub(crate) mod store;
#[cfg(test)]
mod tests;
pub(crate) mod transfer;

use super::{
    curve::{Curve, BODY},
    latest_request::LatestRequest,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf, sync::Mutex};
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
    pub(super) fn valid(&self) -> bool {
        usable(&self.levels)
    }
}

/// No recording has a band further away from its body than this, in decibels.
const FURTHEST_DB: f64 = 120.0;

/// Whether a song can be compared with `curve`. Songs without common bands have no such mean, and
/// a library changed by hand could hold anything.
fn usable(curve: &Curve) -> bool {
    curve.level(BODY).is_some() && curve.stays_within(FURTHEST_DB)
}

/// What the dialog for a new curve needs until the curve is done. It lives only in memory.
#[derive(Default)]
pub(crate) struct Workbench {
    /// The files chosen in the dialog of the system. The interface only learns their keys.
    files: Mutex<HashMap<Uuid, PathBuf>>,
    running: Mutex<LatestRequest>,
}

impl Workbench {
    fn release(&self, files: &[Uuid]) {
        let mut known = self.files.lock().unwrap();
        known.retain(|key, _| !files.contains(key));
    }
}
