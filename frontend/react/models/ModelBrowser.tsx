import { useId, useRef, useState, type ReactNode } from "react";
import { familyName, familySelection, modelFamilies, nativeProfileFamily, type ModelFilter } from "../../model-browser";
import { modelPurpose, modelPurposes, recommendationReason } from "../../model-guidance";
import { profileKey } from "../../creator-models";
import { Switch } from "../../Switch";
import { modelProfile, profileModels } from "../../model-options";
import type { ModelCatalog, ModelSelection } from "../../types";
import { isOfferedProfile, needsEnginePackage, needsFlashSetup } from "../../flash/profile";
import { useI18n } from "../i18n";
import { ModelFamilyList, type ModelFamilyEntry } from "./ModelFamilyList";
import "./model-browser.css";

export function ModelBrowser({ catalog, draft, currentSelection, onChange, compatibleOnly, onCompatibleChange, busy, children, footer }: {
  catalog: ModelCatalog; draft: ModelSelection; onChange: (selection: ModelSelection) => void;
  currentSelection?: ModelSelection | null; compatibleOnly: boolean; onCompatibleChange: (value: boolean) => void; busy: boolean;
  children: ReactNode; footer?: ReactNode;
}) {
  const { t, language } = useI18n();
  const [query, setQuery] = useState(""), [filter, setFilter] = useState<ModelFilter>("all");
  const [previousLegacy, setPreviousLegacy] = useState<ModelSelection>();
  const detailsId = useId();
  const detailsRef = useRef<HTMLDivElement>(null);
  const metadata = modelProfile(catalog, draft);
  const legacy = catalog.ace_step_available === false && !catalog.ace_step_package ? undefined : metadata ? previousLegacy ?? catalog.model_profiles?.["ace-step"] ?? catalog.recommended_profiles.find(selection => !modelProfile(catalog, selection)) : draft;
  const families = legacy ? modelFamilies(catalog, legacy, compatibleOnly, query, filter) : [];
  const profiles = new Map<string, NonNullable<ModelCatalog["profiles"]>[number]>();
  const installed = (catalog.profiles ?? []).filter(item => isOfferedProfile(item, catalog.hardware.platform));
  const terms = query.trim().toLocaleLowerCase().split(/\s+/).filter(Boolean);
  const providerName = (id: string) => catalog.providers.find(item => item.id === id)?.name ?? id;
  for (const item of installed) {
    if (filter === "installed") {
      const files = profileModels(catalog, item.selection);
      if (!files.length || files.some(model => !model.verified)) continue;
    }
    if (filter === "recommended" && !catalog.recommended_profiles.some(selection => profileKey(selection) === profileKey(item.selection))) continue;
    const searchable = [item.name, providerName(item.selection.provider), item.selection.provider, item.selection.synthesis,
      item.runtime.name, ...item.upstream_sources.map(source => source.repository)].join(" ").toLocaleLowerCase();
    if (!terms.every(term => searchable.includes(term))) continue;
    const key = nativeProfileFamily(item);
    if (!profiles.has(key) || item === metadata) profiles.set(key, item);
  }
  const model = catalog.models.find(item => item.file === draft.synthesis && item.provider === draft.provider);
  const provider = catalog.providers.find(item => item.id === draft.provider);
  const recommended = catalog.recommended_profiles.some(item => item.provider === draft.provider && item.synthesis === draft.synthesis);
  const current = currentSelection ?? catalog.selection;
  const active = current.provider === draft.provider && current.synthesis === draft.synthesis && current.language === draft.language;
  const bytes = (value: number) => `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value / 1024 ** 3)} GiB`;
  const reason = catalog.recommended_profiles.some(item => profileKey(item) === profileKey(draft)) && recommendationReason(catalog.hardware, t, bytes, metadata);
  const entries: ModelFamilyEntry[] = [
    ...families.map((family): ModelFamilyEntry => {
      const selection = familySelection(catalog, legacy!, family), purpose = modelPurpose(selection);
      return {
        id: family.id, name: family.name, purpose, selection, recommended: family.recommended,
        icon: family.id.includes("-xl-") ? "xl" : "wave", selected: !metadata && model?.family === family.id,
        details: catalog.expert_mode
          ? `${family.variants.length} ${t("browser_variants")} · ${family.variants.filter(item => item.verified).length} ${t("browser_installed").toLocaleLowerCase()}`
          : t(modelPurposes[purpose].label),
      };
    }),
    ...[...profiles].map(([key, item]): ModelFamilyEntry => {
      const purpose = modelPurpose(item.selection);
      return {
        id: key, name: item.name, purpose, selection: item.selection, experimental: item.experimental, openNative: item.runtime.open_native,
        icon: "note", selected: !!metadata && key === nativeProfileFamily(metadata),
        details: [t(modelPurposes[purpose].label), item.runtime.open_native && t("without_python"),
          needsEnginePackage(item) ? t("engine_missing_short") : !item.available && !needsFlashSetup(item) && t("provider_unavailable_short")].filter(Boolean).join(" · "),
      };
    }),
  ];
  function selectProfile(next: ModelSelection) {
    if (!metadata) setPreviousLegacy(draft);
    if (detailsRef.current) detailsRef.current.scrollTop = 0;
    onChange(next);
  }
  return <div className="model-browser-shell"><div className="model-browser">
    <aside className="model-browser-sidebar" aria-label={t("browser_catalog")}>
      <div className="model-browser-tools">
        <label className="model-search"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6.5" /><path d="m16 16 5 5" /></svg>
          <input type="search" aria-label={t("browser_search")} placeholder={t("browser_search")} value={query} onChange={event => setQuery(event.target.value)} onKeyDown={event => { if (event.key === "Enter") event.preventDefault(); }} />
        </label>
        <div className="model-browser-filters" role="group" aria-label={t("browser_filter")}>
          {(["all", "installed", "recommended"] as const).map(value => <button key={value} type="button" aria-pressed={filter === value} onClick={() => setFilter(value)}>{t(`browser_${value}`)}</button>)}
        </div>
        {catalog.expert_mode && legacy && <Switch className="model-compatible" label={t("picker_compatible")} checked={compatibleOnly} disabled={busy}
          onChange={event => onCompatibleChange(event.target.checked)} />}
      </div>
      <ModelFamilyList entries={entries} controls={detailsId} disabled={busy} onSelect={selectProfile} />
      {!entries.length && <p className="model-browser-empty" role="status">{t("browser_empty")}</p>}
      <div className="model-browser-count">{entries.length} {t("browser_families")}</div>
    </aside>
    <div className="model-browser-main" id={detailsId}>
      <header className="model-detail-heading">
        <div><p>{metadata?.runtime.name ?? provider?.name ?? draft.provider}</p><h4>{metadata?.name ?? familyName(model?.family ?? draft.synthesis)}</h4></div>
        <div className="model-badges">
          {active && <span className="model-badge is-active">{t("browser_active")}</span>}
          {!metadata && <span className={`model-badge${model?.verified ? " is-installed" : ""}`}>{t(model?.verified ? "picker_installed" : model?.present ? "picker_verify" : "picker_missing")}</span>}
          {metadata?.experimental && <span className="model-badge is-experimental">{t("browser_experimental")}</span>}
          {recommended && <span className="model-badge is-recommended">{t("desktop_recommended")}</span>}
        </div>
      </header>
      <div className="model-browser-details" ref={detailsRef}>
        <p className="small">{t(modelPurposes[modelPurpose(draft)].hint)}{reason && ` ${t("desktop_recommended")}: ${reason}`}</p>
        {children}
      </div>
      {footer && <footer className="model-browser-footer">{footer}</footer>}
    </div>
  </div></div>;
}
