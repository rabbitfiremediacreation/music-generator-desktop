//! What the last search for effects found on this computer.
use crate::{error::Result, paths::write_private};
use serde::{Deserialize, Serialize};
use std::path::Path;
use vst3_host_client::{Broken, Effect, Found, PluginId};

const FILE: &str = "effects.json";

#[derive(Debug, Default, Deserialize, Serialize, PartialEq)]
pub(crate) struct Effects {
    /// Whether there was a search at all.
    pub searched: bool,
    pub effects: Vec<Effect>,
    pub broken: Vec<Broken>,
}

impl Effects {
    /// The stored result. A missing or damaged file counts as no search.
    pub fn load(root: &Path) -> Self {
        std::fs::read(root.join(FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// Store the result of a whole search.
    pub fn replace(root: &Path, found: Found) -> Result<Self> {
        Self {
            searched: true,
            effects: found.effects,
            broken: found.broken,
        }
        .saved(root)
    }

    /// Store the result of another look at one bundle and keep all others.
    pub fn update(root: &Path, bundle: &Path, found: Found) -> Result<Self> {
        let mut all = Self::load(root);
        all.effects.retain(|effect| effect.id.bundle != bundle);
        all.broken.retain(|broken| broken.bundle != bundle);
        all.effects.extend(found.effects);
        all.broken.extend(found.broken);
        all.saved(root)
    }

    fn saved(mut self, root: &Path) -> Result<Self> {
        self.effects
            .sort_by_key(|effect| effect.name.to_lowercase());
        write_private(&root.join(FILE), &serde_json::to_vec(&self)?)?;
        Ok(self)
    }

    pub fn has(&self, id: &PluginId) -> bool {
        self.effects.iter().any(|effect| effect.id == *id)
    }

    pub fn has_broken(&self, bundle: &Path) -> bool {
        self.broken.iter().any(|broken| broken.bundle == bundle)
    }
}
