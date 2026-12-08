use super::super::{hex, hub, CONFIG};
use super::data::{
    Catalog, Entry, Family, FileRole, Format, HashOrigin, RuntimeStatus, Status,
    TrainingRevisionStatus,
};
use crate::catalog;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

const SCHEMA: &str = include_str!("../../../../models/lora-catalog.schema.json");
const SCHEMA_VERSION: &str = "1.0.0";

pub(super) fn load(json: &str) -> Result<Catalog, String> {
    let raw: Value = serde_json::from_str(json).map_err(|error| error.to_string())?;
    if raw["schema_version"] != SCHEMA_VERSION {
        return Err("unsupported schema version".into());
    }
    let schema: Value = serde_json::from_str(SCHEMA).map_err(|error| error.to_string())?;
    let validator = jsonschema::options()
        .should_validate_formats(true)
        .build(&schema)
        .map_err(|error| error.to_string())?;
    validator
        .validate(&raw)
        .map_err(|error| error.to_string())?;

    let catalog: Catalog = serde_json::from_value(raw).map_err(|error| error.to_string())?;
    validate(&catalog)?;
    Ok(catalog)
}

fn validate(catalog: &Catalog) -> Result<(), String> {
    let families: HashMap<_, _> = catalog
        .model_families
        .iter()
        .map(|family| (family.id.as_str(), family))
        .collect();
    let entries = &catalog.entries;
    if catalog.model_families.len() != families.len()
        || entries.len()
            != entries
                .iter()
                .map(|entry| &entry.entry_id)
                .collect::<HashSet<_>>()
                .len()
        || entries.len()
            != entries
                .iter()
                .map(|entry| &entry.app_adapter_id)
                .collect::<HashSet<_>>()
                .len()
    {
        return Err("duplicate family, catalog entry or adapter ID".into());
    }

    let models = catalog::catalog();
    for family in &catalog.model_families {
        validate_family(&models, family, entries)?;
    }
    for entry in entries {
        let family = families
            .get(entry.compatibility.family.as_str())
            .ok_or_else(|| format!("{}: unknown family", entry.entry_id))?;
        validate_entry(entry, family, &families)?;
    }

    let community = entries
        .iter()
        .filter(|entry| entry.verification.runtime.status == RuntimeStatus::CommunityReported)
        .map(|entry| &entry.entry_id)
        .collect::<HashSet<_>>();
    let reported = &catalog.verification_scope.community_runtime_test_entry_ids;
    if !references_match(reported, community) {
        return Err("community test references do not match the entries".into());
    }
    Ok(())
}

fn references_match(references: &[String], expected: HashSet<&String>) -> bool {
    let found: HashSet<_> = references.iter().collect();
    found.len() == references.len() && found == expected
}

fn validate_family(
    models: &catalog::Catalog,
    family: &Family,
    entries: &[Entry],
) -> Result<(), String> {
    let valid_selection = |synthesis: &str| {
        if family.provider == "ace-step" {
            return models.models.iter().any(|asset| {
                asset.provider == family.provider
                    && asset.role == "synthesis"
                    && asset.family == family.id
                    && asset.file == synthesis
            });
        }
        models.profiles.iter().any(|profile| {
            profile.selection.provider == family.provider
                && profile.selection.synthesis == synthesis
                && super::super::family(&profile.selection).as_deref() == Some(family.id.as_str())
        })
    };
    if !family
        .synthesis_selections
        .iter()
        .all(|synthesis| valid_selection(synthesis))
    {
        return Err(format!(
            "{}: unknown application model family or synthesis file",
            family.id
        ));
    }
    if family
        .runtime_weights
        .iter()
        .any(|weights| !hex(&weights.revision, 40))
    {
        return Err(format!("{}: invalid runtime weights revision", family.id));
    }
    for (status, ids) in [
        (Status::Curated, &family.curated_entry_ids),
        (Status::Candidate, &family.candidate_entry_ids),
    ] {
        let expected = entries
            .iter()
            .filter(|entry| {
                entry.recommendation.status == status && entry.compatibility.family == family.id
            })
            .map(|entry| &entry.entry_id)
            .collect::<HashSet<_>>();
        if !references_match(ids, expected) {
            return Err(format!("{}: invalid catalog entry references", family.id));
        }
    }
    Ok(())
}

fn validate_entry(
    entry: &Entry,
    family: &Family,
    families: &HashMap<&str, &Family>,
) -> Result<(), String> {
    let compatibility = &entry.compatibility;
    let invalid = |cause| format!("{}: {cause}", entry.entry_id);
    if compatibility.provider != family.provider
        || compatibility.canonical_base_repository != family.base_repository
        || compatibility.canonical_base_subdirectory != family.base_subdirectory
        || compatibility.app_expected_base_revision != family.app_base_revision
        || compatibility.eligible_synthesis_files.len() != family.synthesis_selections.len()
        || !compatibility
            .eligible_synthesis_files
            .iter()
            .all(|file| family.synthesis_selections.contains(file))
        || compatibility.excluded_families.iter().any(|excluded| {
            excluded.family == family.id || !families.contains_key(excluded.family.as_str())
        })
        || (compatibility.training_base_revision_status == TrainingRevisionStatus::Declared)
            != compatibility.training_base_revision.is_some()
    {
        return Err(invalid("inconsistent model family or revision"));
    }
    if entry.source.id() != entry.app_adapter_id || !hub::valid_source(&entry.source) {
        return Err(invalid("incorrect adapter ID or unsafe source"));
    }
    if entry.recommendation.show_by_default && entry.recommendation.status != Status::Curated
        || entry.settings.automatic_apply
        || entry
            .settings
            .suggested_scale
            .is_some_and(|scale| !(0.0..=4.0).contains(&scale))
    {
        return Err(invalid("invalid recommendation or settings policy"));
    }
    if entry.verification.header.size_bytes.checked_add(8)
        != Some(entry.verification.header.fetched_prefix_size_bytes)
    {
        return Err(invalid("invalid tensor header hash scope"));
    }
    validate_files(entry).map_err(invalid)
}

fn validate_files(entry: &Entry) -> Result<(), &'static str> {
    let mut roles = HashSet::new();
    for file in &entry.files {
        let name = match file.role {
            FileRole::PeftConfig => CONFIG,
            FileRole::NativeConfig => "config.json",
            FileRole::Weights => entry.source.weights_name(),
        };
        let path = file
            .path
            .strip_prefix(&entry.source.directory)
            .unwrap_or_default();
        let expected_path = if entry.source.directory.is_empty() {
            Some(path)
        } else {
            path.strip_prefix('/')
        };
        if expected_path != Some(name)
            || file.resolve_url != entry.source.file_url(name)
            || !roles.insert(file.role)
            || file.full_content_sha256_verified
                != (file.sha256_origin == HashOrigin::ComputedFromDownloadedBytes)
        {
            return Err("inconsistent file name, URL, role or hash evidence");
        }
    }
    let weights = entry
        .files
        .iter()
        .find(|file| file.role == FileRole::Weights)
        .ok_or("missing adapter weights")?;
    if weights.full_content_sha256_verified != entry.verification.full_weights_sha256_verified
        || entry
            .files
            .iter()
            .try_fold(0u64, |total, file| total.checked_add(file.size_bytes))
            != Some(entry.download_bytes)
    {
        return Err("incorrect download size or full verification status");
    }
    let valid_format = match entry.format {
        Format::PeftLora => {
            entry.source.weights.is_none()
                && roles.len() == 2
                && roles.contains(&FileRole::PeftConfig)
        }
        Format::NativeDoraRows => {
            entry.source.weights.is_some()
                && roles.len() == 2
                && roles.contains(&FileRole::NativeConfig)
        }
        Format::NativeLora => entry.source.weights.is_some() && roles.len() <= 2,
    };
    if !valid_format {
        return Err("adapter files do not match the format");
    }
    Ok(())
}
