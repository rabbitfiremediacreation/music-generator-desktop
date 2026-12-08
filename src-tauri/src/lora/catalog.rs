//! Offline suggestions from reviewed, revision-pinned LoRA sources.
use super::family;
use crate::{
    catalog::{self as models, Selection},
    error::{message, Result},
    hardware::Hardware,
};
use data::{Catalog, Family, Format, Status};
use std::sync::OnceLock;

mod data;
mod validation;
mod view;

pub(crate) use view::Suggestions;

pub(super) use data::{Entry, FilePin, FileRole};

const EMBEDDED: &str = include_str!("../../../models/lora-catalog.json");

fn catalog() -> Result<&'static Catalog> {
    static CATALOG: OnceLock<Option<Catalog>> = OnceLock::new();
    CATALOG
        .get_or_init(|| match validation::load(EMBEDDED) {
            Ok(catalog) => Some(catalog),
            Err(error) => {
                tracing::error!(%error, "Invalid bundled LoRA catalog");
                None
            }
        })
        .as_ref()
        .ok_or_else(|| message("lora_catalog_invalid"))
}

struct SelectionProfile<'a> {
    models: &'a models::Catalog,
    selection: &'a Selection,
    family: Option<String>,
    available: bool,
}

impl<'a> SelectionProfile<'a> {
    fn resolve(
        models: &'a models::Catalog,
        selection: &'a Selection,
        expert_mode: bool,
        hardware: &Hardware,
    ) -> Self {
        let available = profile_is_available(models, selection, expert_mode, hardware);
        let family = models
            .required(selection)
            .ok()
            .and_then(|_| family(selection));
        Self {
            models,
            selection,
            family,
            available,
        }
    }

    fn matching_family<'b>(&self, catalog: &'b Catalog) -> Option<&'b Family> {
        let family = self.family.as_deref()?;
        catalog.model_families.iter().find(|candidate| {
            candidate.id == family && candidate.provider == self.selection.provider
        })
    }

    fn installable(&self, entry: &Entry) -> bool {
        let compatibility = &entry.compatibility;
        self.available
            && matches!(
                entry.recommendation.status,
                Status::Curated | Status::Candidate
            )
            && supports_format(&self.selection.provider, entry.format)
            && compatibility
                .app_expected_base_revision
                .as_ref()
                .is_none_or(|pin| {
                    self.models.profile(self.selection).is_some_and(|profile| {
                        profile.upstream_sources.iter().any(|source| {
                            Some(&source.repository)
                                == compatibility.canonical_base_repository.as_ref()
                                && &source.revision == pin
                        })
                    })
                })
    }
}

pub(super) fn profile_available(
    selection: &Selection,
    expert_mode: bool,
    hardware: &Hardware,
) -> bool {
    profile_is_available(&models::catalog(), selection, expert_mode, hardware)
}

fn profile_is_available(
    models: &models::Catalog,
    selection: &Selection,
    expert_mode: bool,
    hardware: &Hardware,
) -> bool {
    if selection.provider == "ace-step" && !expert_mode {
        let basic = &models.basic_models;
        return basic.synthesis.contains(&selection.synthesis)
            && basic.language.contains(&selection.language)
            && models
                .required(selection)
                .is_ok_and(|assets| models::memory_bytes(&assets) <= hardware.ram_bytes);
    }
    models
        .ensure_allowed(selection, expert_mode, Some(hardware))
        .is_ok()
}

fn supports_format(provider: &str, format: Format) -> bool {
    matches!(
        (provider, format),
        (
            "ace-step" | "audiocraft" | "diffrhythm2" | super::heartmula::PROVIDER,
            Format::PeftLora
        ) | (
            super::stable_audio::PROVIDER,
            Format::PeftLora | Format::NativeLora | Format::NativeDoraRows
        ) | ("yue2" | super::minimax::PROVIDER, Format::NativeLora)
    )
}

impl Entry {
    fn matches(&self, selection: &Selection, family: &Family) -> bool {
        self.compatibility.provider == selection.provider
            && self.compatibility.family == family.id
            && self
                .compatibility
                .eligible_synthesis_files
                .contains(&selection.synthesis)
    }
}

pub(super) fn suggestions(
    selection: &Selection,
    expert_mode: bool,
    hardware: &Hardware,
) -> Result<Suggestions> {
    let catalog = catalog()?;
    let models = models::catalog();
    let profile = SelectionProfile::resolve(&models, selection, expert_mode, hardware);
    Ok(Suggestions::new(catalog, profile))
}

pub(super) fn installable_entry(
    selection: &Selection,
    catalog_id: &str,
    entry_id: &str,
    expert_mode: bool,
    hardware: &Hardware,
) -> Result<&'static Entry> {
    let catalog = catalog()?;
    if catalog.catalog_id != catalog_id {
        return Err(message("lora_catalog_invalid"));
    }
    let models = models::catalog();
    let profile = SelectionProfile::resolve(&models, selection, expert_mode, hardware);
    let unavailable = || message("lora_catalog_entry_unavailable");
    let family = profile.matching_family(catalog).ok_or_else(unavailable)?;
    catalog
        .entries
        .iter()
        .find(|entry| {
            entry.entry_id == entry_id
                && entry.matches(selection, family)
                && profile.installable(entry)
        })
        .ok_or_else(unavailable)
}

/// Resolve the checked namespace aliases and exact checkpoint paths from the catalog.
pub(super) fn ace_family(repository: &str) -> Option<&'static str> {
    let repository = repository
        .strip_prefix("https://huggingface.co/")
        .unwrap_or(repository);
    let catalog = catalog().ok()?;
    let family = catalog.model_families.iter().find(|family| {
        family.provider == "ace-step"
            && family
                .base_repository
                .iter()
                .chain(&family.base_repository_aliases)
                .any(|base| {
                    if family.base_subdirectory.is_empty() {
                        repository == base
                    } else {
                        repository.rsplit_once('/')
                            == Some((base.as_str(), family.base_subdirectory.as_str()))
                    }
                })
    });
    family.map(|family| family.id.as_str()).or_else(|| {
        // The published Turbo config uses this legacy name for the checkpoint subdirectory.
        catalog
            .entries
            .iter()
            .find(|entry| {
                entry.compatibility.provider == "ace-step"
                    && entry.compatibility.family == "acestep-v15-turbo"
                    && entry.compatibility.declared_base_repository.as_deref() == Some(repository)
            })
            .map(|entry| entry.compatibility.family.as_str())
    })
}

/// Only exact official repository tags are useful as optional keyword search filters.
pub(super) fn ace_search_base(selection: &Selection) -> Option<&'static str> {
    let family = family(selection)?;
    catalog()
        .ok()?
        .model_families
        .iter()
        .find(|candidate| {
            candidate.provider == "ace-step"
                && candidate.id == family
                && candidate.base_subdirectory.is_empty()
        })?
        .base_repository
        .as_deref()
        .filter(|repository| repository.starts_with("ACE-Music/"))
}

#[cfg(test)]
mod tests;
