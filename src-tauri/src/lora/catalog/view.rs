use super::super::Source;
use super::{
    data::{Catalog, DcwScalers, Family, Runtime, Status},
    Entry, SelectionProfile,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub(crate) struct Suggestions {
    pub(super) catalog_id: &'static str,
    pub(super) family: Option<String>,
    pub(super) profile_available: bool,
    pub(super) suggestions: Vec<Suggestion>,
}

#[derive(Debug, Serialize)]
pub(super) struct Suggestion {
    pub(super) entry_id: &'static str,
    app_adapter_id: &'static str,
    pub(super) name: &'static str,
    pub(super) source: &'static Source,
    pub(super) source_url: String,
    pub(super) family: &'static str,
    download_bytes: u64,
    pub(super) license: LicenseEvidence,
    pub(super) base_licenses: Vec<BaseLicense>,
    pub(super) training_base_revision: Option<&'static str>,
    canonical_base_repository: Option<&'static str>,
    canonical_base_subdirectory: &'static str,
    pub(super) observed_base_revision: Option<&'static str>,
    app_expected_base_revision: Option<&'static str>,
    runtime_revisions: Vec<RuntimeRevision>,
    reviewed_at: &'static str,
    evidence_urls: &'static [String],
    pub(super) runtime: &'static Runtime,
    full_weights_sha256_verified: bool,
    pub(super) status: Status,
    pub(super) show_by_default: bool,
    pub(super) installable: bool,
    suggested_scale: Option<f64>,
    native_dcw_mapping: Option<&'static DcwScalers>,
    notes_de: &'static str,
}

#[derive(Debug, Serialize)]
pub(super) struct LicenseEvidence {
    pub(super) identifier: Option<String>,
    evidence_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub(super) struct BaseLicense {
    repository: String,
    #[serde(flatten)]
    pub(super) license: LicenseEvidence,
}

#[derive(Debug, Serialize)]
struct RuntimeRevision {
    repository: &'static str,
    revision: &'static str,
}

impl Suggestion {
    fn new(entry: &'static Entry, family: &'static Family, profile: &SelectionProfile<'_>) -> Self {
        let compatibility = &entry.compatibility;
        let identifier = entry
            .license
            .spdx_id
            .as_ref()
            .or(entry.license.custom_name.as_ref())
            .or(entry.license.declared_identifier.as_ref())
            .cloned();
        Self {
            entry_id: &entry.entry_id,
            app_adapter_id: &entry.app_adapter_id,
            name: &entry.name,
            source: &entry.source,
            source_url: entry.source_url(),
            family: &family.id,
            download_bytes: entry.download_bytes,
            license: LicenseEvidence {
                identifier,
                evidence_url: Some(entry.license.evidence_url.clone()),
            },
            base_licenses: base_licenses(family, profile),
            training_base_revision: compatibility.training_base_revision.as_deref(),
            canonical_base_repository: compatibility.canonical_base_repository.as_deref(),
            canonical_base_subdirectory: &compatibility.canonical_base_subdirectory,
            observed_base_revision: family.observed_base_revision.as_deref(),
            app_expected_base_revision: compatibility.app_expected_base_revision.as_deref(),
            runtime_revisions: family
                .runtime_weights
                .iter()
                .map(|weights| RuntimeRevision {
                    repository: &weights.repository,
                    revision: &weights.revision,
                })
                .collect(),
            reviewed_at: &entry.verification.reviewed_at,
            evidence_urls: &entry.evidence_urls,
            runtime: &entry.verification.runtime,
            full_weights_sha256_verified: entry.verification.full_weights_sha256_verified,
            status: entry.recommendation.status,
            show_by_default: entry.recommendation.show_by_default,
            installable: profile.installable(entry),
            suggested_scale: entry.settings.suggested_scale,
            native_dcw_mapping: entry
                .settings
                .native_dcw_mapping
                .as_ref()
                .filter(|_| family.id != "acestep-v15-turbo"),
            notes_de: &entry.recommendation.notes_de,
        }
    }
}

fn base_licenses(family: &Family, profile: &SelectionProfile<'_>) -> Vec<BaseLicense> {
    if let Some(profile) = profile.models.profile(profile.selection) {
        return profile
            .upstream_sources
            .iter()
            .map(|source| BaseLicense {
                repository: source.repository.clone(),
                license: LicenseEvidence {
                    identifier: Some(source.license.clone()),
                    evidence_url: Some(source.license_url.clone()),
                },
            })
            .collect();
    }
    let upstream = reviewed_ace_license(family);
    let weights = family
        .runtime_weights
        .iter()
        .filter(|weights| weights.declared_license_spdx.is_some())
        .map(|weights| BaseLicense {
            repository: weights.repository.clone(),
            license: LicenseEvidence {
                identifier: weights.declared_license_spdx.clone(),
                evidence_url: weights.license_url.clone(),
            },
        });
    upstream.into_iter().chain(weights).collect()
}

fn reviewed_ace_license(family: &Family) -> Option<BaseLicense> {
    let repository = family.base_repository.as_deref()?;
    let revision = family.observed_base_revision.as_deref()?;
    const REVIEWED_MIT_SOURCES: [(&str, &str); 3] = [
        (
            "ACE-Music/acestep-v15-base",
            "e432212fec32b8965a14ffa57ae653438d6abd14",
        ),
        (
            "ACE-Music/acestep-v15-sft",
            "c410d249e71ea9385a7b586865e65b1473e1098d",
        ),
        (
            "ACE-Music/Ace-Step1.5",
            "19671f406d603126926c1b7e2adc169acbcade22",
        ),
    ];
    REVIEWED_MIT_SOURCES
        .contains(&(repository, revision))
        .then(|| BaseLicense {
            repository: repository.into(),
            license: LicenseEvidence {
                identifier: Some("MIT".into()),
                evidence_url: Some(format!(
                    "https://huggingface.co/{repository}/blob/{revision}/README.md"
                )),
            },
        })
}

impl Suggestions {
    pub(super) fn new(catalog: &'static Catalog, profile: SelectionProfile<'_>) -> Self {
        let mut suggestions = Vec::new();
        if let Some(family) = profile.matching_family(catalog) {
            let mut entries: Vec<_> = catalog
                .entries
                .iter()
                .filter(|entry| entry.matches(profile.selection, family))
                .collect();
            entries.sort_by_key(|entry| entry.recommendation.priority);
            suggestions = entries
                .into_iter()
                .map(|entry| Suggestion::new(entry, family, &profile))
                .collect();
        }
        Self {
            catalog_id: &catalog.catalog_id,
            family: profile.family,
            profile_available: profile.available,
            suggestions,
        }
    }
}

impl Entry {
    fn source_url(&self) -> String {
        let source = &self.source;
        let route = if source.weights.is_some() {
            "blob"
        } else {
            "tree"
        };
        let mut url = format!(
            "https://huggingface.co/{}/{route}/{}",
            source.repository, source.revision
        );
        for component in [Some(source.directory.as_str()), source.weights.as_deref()]
            .into_iter()
            .flatten()
        {
            if !component.is_empty() {
                url.push('/');
                url.push_str(component);
            }
        }
        url
    }
}
