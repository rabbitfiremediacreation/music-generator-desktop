import catalog from "../models/lora-catalog.json";
import type { LoraRuntimeEvidence, LoraSuggestion, LoraSuggestions, ModelSelection } from "./types";

export function previewLoraSuggestions(selection: ModelSelection): LoraSuggestions {
  const family = catalog.model_families.find(item =>
    item.provider === selection.provider && item.synthesis_selections.includes(selection.synthesis));
  const suggestions = family ? catalog.entries
    .filter(entry => entry.compatibility.family === family.id && entry.compatibility.eligible_synthesis_files.includes(selection.synthesis))
    .sort((left, right) => left.recommendation.priority - right.recommendation.priority)
    .map((entry): LoraSuggestion => {
      const { source, license, compatibility, verification, recommendation, settings } = entry;
      const location = [source.directory, source.weights].filter(Boolean).join("/");
      return {
        entry_id: entry.entry_id,
        app_adapter_id: entry.app_adapter_id,
        name: entry.name,
        source,
        source_url: `https://huggingface.co/${source.repository}/${source.weights ? "blob" : "tree"}/${source.revision}${location ? `/${location}` : ""}`,
        family: family.id,
        download_bytes: entry.download_bytes,
        license: { identifier: license.spdx_id ?? license.custom_name ?? license.declared_identifier, evidence_url: license.evidence_url },
        base_licenses: family.runtime_weights.flatMap(item => "declared_license_spdx" in item ? [{
          repository: item.repository, identifier: item.declared_license_spdx, evidence_url: item.license_url,
        }] : []),
        training_base_revision: compatibility.training_base_revision,
        canonical_base_repository: compatibility.canonical_base_repository,
        canonical_base_subdirectory: compatibility.canonical_base_subdirectory,
        observed_base_revision: family.observed_base_revision,
        app_expected_base_revision: compatibility.app_expected_base_revision,
        runtime_revisions: family.runtime_weights.map(({ repository, revision }) => ({ repository, revision })),
        reviewed_at: verification.reviewed_at,
        evidence_urls: entry.evidence_urls,
        runtime: { ...verification.runtime, status: verification.runtime.status as LoraRuntimeEvidence["status"] },
        full_weights_sha256_verified: verification.full_weights_sha256_verified,
        status: recommendation.status as LoraSuggestion["status"],
        show_by_default: recommendation.show_by_default,
        installable: false,
        suggested_scale: settings.suggested_scale,
        native_dcw_mapping: settings.native_dcw_mapping ?? null,
        notes_de: recommendation.notes_de,
      };
    }) : [];
  return { catalog_id: catalog.catalog_id, family: family?.id ?? null, profile_available: false, suggestions };
}
