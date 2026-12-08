import { useId, useState, type ReactNode } from "react";
import { useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import { familyName } from "../../model-browser";
import type { LoraSuggestion, ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { LoraDownloadButton, loraSize, loraSourceUrl } from "./LoraDetails";
import { loraError } from "./lora-labels";
import { ProfileLink } from "./ProfileLink";

export function LoraSuggestions({ selection, family, expertMode, installed, disabled, onInstall }: {
  selection: ModelSelection;
  family?: string;
  expertMode: boolean;
  installed: ReadonlySet<string>;
  disabled: boolean;
  onInstall: (catalogId: string, suggestion: LoraSuggestion) => void;
}) {
  const { t, language } = useI18n();
  const heading = useId();
  const catalog = useQuery({
    queryKey: ["models", "lora-suggestions", selection, family, expertMode],
    queryFn: () => backend.listLoraSuggestions(selection), networkMode: "always", retry: false,
  });
  const familyId = catalog.data?.family ?? family ?? selection.synthesis;
  const name = familyId === "acestep-v15-sft" ? "Standard SFT" : familyName(familyId);
  const suggestions = catalog.data?.suggestions ?? [];
  const defaults = suggestions.filter(item => item.status === "curated" && item.show_by_default);
  const other = suggestions.filter(item => item.status === "curated" && !item.show_by_default);
  const candidates = suggestions.filter(item => item.status === "candidate");
  const restricted = suggestions.filter(item => item.status === "held" || item.status === "research_only");
  function card(item: LoraSuggestion) {
    const catalogId = catalog.data!.catalog_id;
    return <SuggestionCard key={item.entry_id} item={item} disabled={disabled} installed={installed.has(item.app_adapter_id)} onInstall={() => onInstall(catalogId, item)} />;
  }

  return <section className="lora-section" aria-labelledby={heading}>
    <h5 id={heading}>{t("lora_suggestions", name)}</h5>
    {catalog.isPending && <p className="small" role="status">{t("lora_catalog_loading")}</p>}
    {catalog.error && <p className="setup-error" role="alert">{loraError(catalog.error, language)}</p>}
    {catalog.data && !suggestions.length && <p className="small" role="status">{t("lora_no_suggestions", name)}</p>}
    {!!suggestions.length && !defaults.length && !other.length && <p className="small" role="status">{t("lora_no_recommendation")}</p>}
    {catalog.data?.family && !catalog.data.profile_available && !suggestions.length && <p className="small">{t("lora_unavailable")}</p>}
    {defaults.map(card)}
    {other.length > 0 && <SuggestionGroup title={t("lora_more_options")}>{other.map(card)}</SuggestionGroup>}
    {candidates.length > 0 && <SuggestionGroup title={t("lora_candidates")}>{candidates.map(card)}</SuggestionGroup>}
    {restricted.length > 0 && <SuggestionGroup title={t("lora_restricted")}>{restricted.map(card)}</SuggestionGroup>}
  </section>;
}

function SuggestionGroup({ title, children }: { title: string; children: ReactNode }) {
  const [open, setOpen] = useState(false);
  return <details className="model-picker-disclosure" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>{title}</summary>
    {open && <div className="lora-section">{children}</div>}
  </details>;
}

function SuggestionCard({ item, installed, disabled, onInstall }: { item: LoraSuggestion; installed: boolean; disabled: boolean; onInstall: () => void }) {
  const { t, language } = useI18n();
  const restricted = item.status === "held" || item.status === "research_only";
  const runtimeText = {
    not_run: "lora_runtime_not_run",
    community_reported: item.entry_id === "tts-agi-acestep-vocals-d" ? "lora_lee_report" : "lora_community_report",
    reproduced: "lora_runtime_reproduced",
  } as const;
  const runtimeNotice = t(runtimeText[item.runtime.status]);
  const detailTitle = t("lora_review");
  return <article className="model-download-card" aria-label={item.name}>
    <ProfileLink url={item.source_url}>{item.name}</ProfileLink>
    <p className="small">{t("lora_base")} <code>{item.family}</code> · {loraSize(item.download_bytes, language)}</p>
    <p className="small">{t("lora_adapter_license")} {item.license.identifier ?? t("lora_license_unknown")} · {t("lora_adapter_revision")} <code>{item.source.revision.slice(0, 12)}</code></p>
    <p className="small">{t("lora_sources_reviewed")}</p>
    <p className="small">{item.runtime.evidence_url ? <ProfileLink url={item.runtime.evidence_url}>{runtimeNotice}</ProfileLink> : runtimeNotice}</p>
    {item.status === "held" && <p className="small">{t(item.license.identifier === null ? "lora_held_license" :
      item.family === "MiniMax-Music3" ? "lora_held_release" : "lora_held")}</p>}
    {item.status === "research_only" && <p className="small">{t("lora_research_only")}</p>}
    {!restricted && !item.installable && !installed && <p className="small">{t("lora_unavailable")}</p>}
    <details className="lora-review">
      <summary aria-label={`${detailTitle} · ${item.name}`}>{detailTitle}</summary>
      <SuggestionReview item={item} />
    </details>
    {!restricted && (item.installable || installed) &&
      <LoraDownloadButton name={item.name} installed={installed} disabled={disabled} onDownload={onInstall} />}
  </article>;
}

function SuggestionReview({ item }: { item: LoraSuggestion }) {
  const { t, language } = useI18n();
  const date = new Intl.DateTimeFormat(language, { dateStyle: "medium", timeZone: "UTC" }).format(new Date(item.reviewed_at));
  const license = item.license.identifier ?? t("lora_license_unknown");
  const settings = item.native_dcw_mapping;
  const original = [item.canonical_base_repository, item.canonical_base_subdirectory].filter(Boolean).join("/");
  const originalUrl = item.canonical_base_repository && item.observed_base_revision && loraSourceUrl({
    repository: item.canonical_base_repository, revision: item.observed_base_revision, directory: item.canonical_base_subdirectory,
  });
  return <div className="small lora-evidence">
    <p>{t("lora_review_date")} <time dateTime={item.reviewed_at}>{date}</time></p>
    <p>{t("lora_adapter_revision")} <code>{item.source.revision}</code></p>
    <p>{item.training_base_revision ? <>{t("lora_training_revision")} <code>{item.training_base_revision}</code></> : t("lora_training_revision_unknown")}</p>
    {original && <p>{t("lora_original_base")} {originalUrl ? <ProfileLink url={originalUrl}>{original}</ProfileLink> : <code>{original}</code>}</p>}
    {item.observed_base_revision && <p>{t("lora_observed_base_revision")} <code>{item.observed_base_revision}</code></p>}
    {item.app_expected_base_revision && <p>{t("lora_expected_base_revision")} <code>{item.app_expected_base_revision}</code></p>}
    {item.runtime.adapter_revision_reported && <p>{t("lora_reported_revision")} <code>{item.runtime.adapter_revision_reported}</code></p>}
    <p>{t("lora_adapter_license")} {item.license.evidence_url ? <ProfileLink url={item.license.evidence_url}>{license}</ProfileLink> : license}</p>
    {item.base_licenses.length > 0 && <><p>{t("lora_base_licenses")}</p>
      <ul>{item.base_licenses.map(({ repository, identifier, evidence_url }) => <li key={`${repository}-${identifier}-${evidence_url}`}>
        {repository} · {evidence_url ? <ProfileLink url={evidence_url}>{identifier ?? t("lora_license_unknown")}</ProfileLink> : identifier ?? t("lora_license_unknown")}
      </li>)}</ul>
    </>}
    {item.runtime_revisions.length > 0 && <><p>{t("lora_runtime_revisions")}</p>
      <ul>{item.runtime_revisions.map(({ repository, revision }) => <li key={`${repository}-${revision}`}>{repository} · <code>{revision}</code></li>)}</ul>
    </>}
    {!item.full_weights_sha256_verified && <p>{t("lora_weights_hash_unchecked")}</p>}
    {item.suggested_scale !== null && <p>{t("lora_suggested_scale", item.suggested_scale.toLocaleString(language))}
      {item.license.evidence_url && <> · <ProfileLink url={item.license.evidence_url}>{t("lora_settings_source")}</ProfileLink></>}
    </p>}
    {settings && <><p>{t("lora_dcw_hint")}</p>
      <p><code>ace.dcw_scaler={settings["ace.dcw_scaler"]}</code> · <code>ace.dcw_high_scaler={settings["ace.dcw_high_scaler"]}</code></p>
    </>}
    {item.evidence_urls.length > 0 && <><p>{t("lora_review_evidence")}</p>
      <ul>{item.evidence_urls.map(url => <li key={url}><ProfileLink url={url}>{url}</ProfileLink></li>)}</ul>
    </>}
  </div>;
}
