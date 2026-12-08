use super::super::Source;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub(super) struct Catalog {
    pub(super) catalog_id: String,
    pub(super) verification_scope: VerificationScope,
    pub(super) model_families: Vec<Family>,
    pub(super) entries: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
pub(super) struct VerificationScope {
    pub(super) community_runtime_test_entry_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Family {
    pub(super) id: String,
    pub(super) provider: String,
    pub(super) synthesis_selections: Vec<String>,
    pub(super) base_repository: Option<String>,
    pub(super) base_subdirectory: String,
    pub(super) base_repository_aliases: Vec<String>,
    pub(super) observed_base_revision: Option<String>,
    pub(super) app_base_revision: Option<String>,
    pub(super) runtime_weights: Vec<RuntimeWeights>,
    pub(super) curated_entry_ids: Vec<String>,
    pub(super) candidate_entry_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct RuntimeWeights {
    pub(super) repository: String,
    pub(super) revision: String,
    pub(super) declared_license_spdx: Option<String>,
    pub(super) license_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(in crate::lora) struct Entry {
    pub(super) entry_id: String,
    pub(super) name: String,
    pub(in crate::lora) app_adapter_id: String,
    pub(in crate::lora) source: Source,
    pub(super) format: Format,
    pub(in crate::lora) compatibility: Compatibility,
    pub(in crate::lora) files: Vec<FilePin>,
    pub(super) download_bytes: u64,
    pub(super) license: AdapterLicense,
    pub(super) verification: Verification,
    pub(super) recommendation: Recommendation,
    pub(super) settings: SettingsAdvice,
    pub(super) evidence_urls: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Format {
    PeftLora,
    NativeLora,
    NativeDoraRows,
}

#[derive(Debug, Deserialize)]
pub(in crate::lora) struct Compatibility {
    pub(super) provider: String,
    pub(in crate::lora) family: String,
    pub(super) declared_base_repository: Option<String>,
    pub(super) canonical_base_repository: Option<String>,
    pub(super) canonical_base_subdirectory: String,
    pub(in crate::lora) training_base_revision: Option<String>,
    pub(super) training_base_revision_status: TrainingRevisionStatus,
    pub(super) app_expected_base_revision: Option<String>,
    pub(super) eligible_synthesis_files: Vec<String>,
    pub(super) excluded_families: Vec<ExcludedFamily>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum TrainingRevisionStatus {
    Declared,
    NotDeclared,
}

#[derive(Debug, Deserialize)]
pub(super) struct ExcludedFamily {
    pub(super) family: String,
}

#[derive(Debug, Deserialize)]
pub(in crate::lora) struct FilePin {
    pub(in crate::lora) path: String,
    pub(in crate::lora) role: FileRole,
    pub(in crate::lora) size_bytes: u64,
    pub(in crate::lora) sha256: String,
    pub(super) sha256_origin: HashOrigin,
    pub(super) full_content_sha256_verified: bool,
    pub(in crate::lora) resolve_url: String,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::lora) enum FileRole {
    PeftConfig,
    NativeConfig,
    Weights,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum HashOrigin {
    ComputedFromDownloadedBytes,
    HuggingfaceLfsMetadata,
}

#[derive(Debug, Deserialize)]
pub(super) struct AdapterLicense {
    pub(super) spdx_id: Option<String>,
    pub(super) declared_identifier: Option<String>,
    pub(super) custom_name: Option<String>,
    pub(super) evidence_url: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Verification {
    pub(super) header: Header,
    pub(super) full_weights_sha256_verified: bool,
    pub(super) runtime: Runtime,
    pub(super) reviewed_at: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Header {
    pub(super) size_bytes: u64,
    pub(super) fetched_prefix_size_bytes: u64,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Runtime {
    pub(super) status: RuntimeStatus,
    evidence_url: Option<String>,
    reported_at: Option<String>,
    app_build: Option<String>,
    os: Option<String>,
    adapter_revision_reported: Option<String>,
    base_revision_reported: Option<String>,
    base_synthesis_file_reported: Option<String>,
    engine_revision_reported: Option<String>,
    performed_by_this_audit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RuntimeStatus {
    NotRun,
    CommunityReported,
    Reproduced,
}

#[derive(Debug, Deserialize)]
pub(super) struct Recommendation {
    pub(super) status: Status,
    pub(super) show_by_default: bool,
    pub(super) priority: u32,
    pub(super) notes_de: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Status {
    Curated,
    Candidate,
    Held,
    ResearchOnly,
}

#[derive(Debug, Deserialize)]
pub(super) struct SettingsAdvice {
    pub(super) automatic_apply: bool,
    pub(super) suggested_scale: Option<f64>,
    pub(super) native_dcw_mapping: Option<DcwScalers>,
}

#[derive(Debug, Deserialize, Serialize)]
pub(super) struct DcwScalers {
    #[serde(rename = "ace.dcw_scaler")]
    scaler: f64,
    #[serde(rename = "ace.dcw_high_scaler")]
    high_scaler: f64,
}
