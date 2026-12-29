import { useEffect, useId, useRef, useState } from "react";
import { useMutationState } from "@tanstack/react-query";
import { backend } from "../../backend";
import { profileKey } from "../../creator-models";
import { modelErrorText } from "../../expert-mode";
import { EasyInstall } from "../../easy/EasyInstall";
import { easyModel, type EasyModel } from "../../easy/models";
import { easyInstallKey } from "../../easy/useEasyInstall";
import { needsEngine, profile } from "../../model-options";
import { profileUnavailableText } from "../../model-unavailable";
import { FlashSetup } from "../../flash/FlashSetup";
import { needsFlashRuntime, needsFlashSetup, recommendedFlashVariant } from "../../flash/profile";
import { useFlashSetup } from "../../flash/useFlashSetup";
import type { ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { ModelSelectFields } from "./ModelSelectFields";
import { ModelDownloadProgress } from "./ModelDownloadProgress";
import { ModelBrowser } from "./ModelBrowser";
import { ModelProfileFiles } from "./ModelProfileFiles";
import { ModelProfileDetails } from "./ModelProfileDetails";
import { ModelRunHistory } from "./ModelRunHistory";
import { ModelLicenseSummary } from "./ModelLicenseSummary";
import { LoraManager } from "./LoraManager";
import { TitleModelCard } from "./TitleModelCard";
import { VisionModelCard } from "./VisionModelCard";
import { useModelDialog } from "./useModelDialog";

export interface ModelManagerProps {
  selection: ModelSelection | null; currentSelection: ModelSelection | null;
  selectionRevision: number; onUse: (selection: ModelSelection, before: number) => void;
  onOpenSettings?: () => void; onOpenEngines?: () => void; onRecommendedSteps?: (steps: number) => void; disabled?: boolean;
  showTitleModel?: boolean;
}

export function ModelManager({ selection, currentSelection, selectionRevision, onUse, onOpenSettings, onOpenEngines, onRecommendedSteps, disabled = false, showTitleModel = true }: ModelManagerProps) {
  const { t, language } = useI18n();
  const licenseId = useId();
  const state = useModelDialog(selection, selectionRevision, onUse);
  const { draft } = state;
  const snapshot = state.catalog.data;
  const catalog = snapshot && state.settings.data ? { ...snapshot, expert_mode: state.settings.data.expert_mode, recommended_profiles: state.settings.data.recommended_profiles ?? snapshot.recommended_profiles } : snapshot;
  const [compatible, setCompatible] = useState(true), [error, setError] = useState<unknown>(null), [loadingSteps, setLoadingSteps] = useState(false);
  const mounted = useRef(false), recommendation = useRef(0);
  const intent = useRef({ draft, currentSelection, selectionRevision });
  if (intent.current.draft !== draft || intent.current.currentSelection !== currentSelection || intent.current.selectionRevision !== selectionRevision) {
    recommendation.current++;
    intent.current = { draft, currentSelection, selectionRevision };
  }
  useEffect(() => {
    const requests = recommendation;
    mounted.current = true;
    return () => { mounted.current = false; requests.current++; };
  }, []);
  const bytes = (value: number) => `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value / 1024 ** 3)} GiB`;
  const selected = catalog && draft ? profile(catalog, draft) : null;
  const metadata = selected?.metadata;
  const flashPending = needsFlashSetup(metadata);
  const withRuntime = flashPending && needsFlashRuntime(metadata);
  const flash = useFlashSetup({ enabled: flashPending, withRuntime, onReady: () => state.apply(false) });
  const installs = useMutationState({ filters: { mutationKey: easyInstallKey, status: "pending" }, select: mutation => mutation.state.variables as EasyModel | undefined });
  const withEngine = !!catalog && !!draft && (needsEngine(catalog, draft) || installs.some(model => model?.value === profileKey(draft)));
  const busy = state.busy || flash.setup.isPending || installs.length > 0;
  const downloadBusy = state.busy && !state.adopt.isPending;
  const formerStarter = !!catalog && !!draft && !metadata && !catalog.expert_mode && !!selected?.allowed &&
    !catalog.recommended_profiles.some(item => profileKey(item) === profileKey(draft));
  const showLicense = !!metadata || draft?.provider === "ace-step";
  const manual = metadata?.acquisition === "manual";
  const yue2 = metadata?.selection.provider === "yue2";
  const evaluation = metadata?.usage.noncommercial_evaluation;
  const canInstall = withEngine || (metadata?.available ?? (catalog?.providers.some(provider => provider.id === draft?.provider && provider.status === "available") || false));
  const verifyOnly = manual && !canInstall;
  const canApply = canInstall || verifyOnly;
  const existing = catalog && draft && catalog.selection.provider === draft.provider && catalog.selection.synthesis === draft.synthesis && catalog.selection.language === draft.language;
  const spaceLow = !manual && !!selected && catalog?.free_bytes !== null && catalog?.free_bytes !== undefined && selected.download > 0 && selected.download + 512 * 1024 ** 2 > catalog.free_bytes;
  const missingFiles = selected?.models.some(model => !model.present);
  const missingImport = manual && missingFiles;
  const blocked = disabled || !selected || busy || missingImport ||
    (verifyOnly ? !selected.complete || selected.filesVerified :
      !selected.valid || !selected.allowed || (!selected.compatible && !existing) || spaceLow);
  async function recommendedSteps() {
    if (!draft || !currentSelection || currentSelection.synthesis !== draft.synthesis || currentSelection.provider !== draft.provider) { setError(new Error(t("picker_select_first"))); return; }
    const request = ++recommendation.current;
    setLoadingSteps(true); setError(null);
    try {
      const policy = await backend.generationPolicy(draft);
      if (!mounted.current || request !== recommendation.current) return;
      if (policy.recommended_steps) { onRecommendedSteps?.(policy.recommended_steps); state.setMessage(`${t("iterations")}: ${policy.recommended_steps}`); }
    } catch (failure) { if (mounted.current && request === recommendation.current) setError(failure); }
    finally { if (mounted.current) setLoadingSteps(false); }
  }
  const failure = error || state.install.error || state.title.error || state.cancel.error;
  const verifyLabel = evaluation ? "provider_evaluation_verify" : manual ? "provider_verify_import" : "picker_verify_use";
  let actionLabel = verifyLabel;
  if (verifyOnly) actionLabel = selected?.filesVerified ? "provider_import_verified" : "provider_verify_only";
  else if (selected?.verified) actionLabel = evaluation ? "provider_evaluation_use" : "picker_use";
  else if (!manual && selected?.download) actionLabel = evaluation ? "provider_evaluation_download" : "picker_download_use";
  const footer = catalog && selected && (selected.complete || canApply || metadata) && <>
    {showLicense && <ModelLicenseSummary id={licenseId} profile={metadata} />}
    <div className="model-download-footer">
      <dl className="model-requirements">
        {selected.complete && <div><dt>{t("picker_memory")}</dt><dd>{bytes(selected.memory)}</dd></div>}
        {(canInstall || flashPending) && !withEngine && !manual && selected.download > 0 && <>
          <div><dt>{t("picker_download")}</dt><dd>{bytes(selected.download)}</dd></div>
          <div><dt>{t("browser_free_space")}</dt><dd>{catalog.free_bytes === null ? "—" : bytes(catalog.free_bytes)}</dd></div>
        </>}
      </dl>
      {withEngine && <EasyInstall key={profileKey(draft)} model={easyModel(catalog, draft)} catalog={catalog} licenseId={showLicense ? licenseId : undefined}
        disabled={disabled || state.busy || !selected.allowed || !selected.compatible} onReady={next => { onUse(next, selectionRevision); state.setMessage("picker_selected"); }} />}
      {canApply && !flashPending && !withEngine && <div className="model-download-actions">
        {downloadBusy && <button type="button" className="sek" disabled={state.cancel.isPending} onClick={() => state.cancel.mutate()}>{t(manual ? "provider_cancel_verification" : "picker_cancel_download")}</button>}
        <button type="button" className="aktion" aria-describedby={showLicense ? licenseId : undefined} disabled={blocked} onClick={() => state.apply(verifyOnly)}>
          {!manual && selected.download > 0 && <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" aria-hidden="true"><path d="M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5" /></svg>}
          {t(actionLabel)}
        </button>
      </div>}
      {flashPending && !withEngine && <FlashSetup flash={flash} modelBytes={selected.download} modelSpaceLow={spaceLow} disabled={disabled || busy || !selected.allowed}
        withRuntime={withRuntime} recommended={withRuntime ? recommendedFlashVariant(catalog) : undefined} />}
    </div>
    {canApply && !flashPending && !verifyOnly && selected.allowed && !selected.compatible && <p className="setup-error">{t("picker_low_ram")}</p>}
    {canApply && !flashPending && !withEngine && <>
      {spaceLow && <p className="setup-error">{t("browser_space_low")}</p>}
      <ModelDownloadProgress busy={downloadBusy} message={state.message === "picker_selected" || state.message === "provider_import_verified" ? t(state.message) : state.message} />
      {failure && <p className="setup-error" role="alert">{modelErrorText(failure, t)}</p>}
    </>}
  </>;
  return <section className="model-manager" aria-label={t("picker_title")}>
    {state.catalog.isPending && <p role="status">{t("desktop_checking")}</p>}
    {state.catalog.error && <div><p role="alert" className="setup-error">{modelErrorText(state.catalog.error, t)}</p><button type="button" className="sek" onClick={() => void state.catalog.refetch()}>{t("settings_retry")}</button></div>}
    {catalog && !draft && <div><p role="status">{t("engine_install_required")}</p>{onOpenEngines && <button type="button" className="sek" onClick={onOpenEngines}>{t("settings_page_engines")}</button>}</div>}
    {catalog && draft && selected && <ModelBrowser catalog={catalog} draft={draft} currentSelection={currentSelection} onChange={state.setDraft} compatibleOnly={compatible} onCompatibleChange={setCompatible} busy={busy || disabled} footer={footer}>
      {metadata && <>
        <p className="small">{metadata.capabilities.output_kind === "midi" ? t("midi_format") : metadata.capabilities.bars?.length
          ? t("clip_duration_hint", metadata.capabilities.bars.join(" / "), metadata.capabilities.max_duration)
          : `${t(yue2 ? "provider_duration_limit" : metadata.capabilities.reference_audio ? "mulacover_maximum_duration" : "length")} · ${t("provider_duration_hint", metadata.capabilities.min_duration, metadata.capabilities.max_duration)}`}</p>
        {metadata.runtime_note && <p className="small" role="note">{t(metadata.runtime_note)}</p>}
        {!metadata.available && !flashPending && !withEngine && <p className="setup-error" role="status">{profileUnavailableText(metadata, t, bytes)}</p>}
      </>}
      <ModelRunHistory selection={draft} />
      <section className="model-download-card" aria-label={t("browser_download_options")}>
        <h5>{t("browser_download_options")}</h5>
        <ModelSelectFields catalog={catalog} draft={draft} metadata={metadata} onChange={state.setDraft} compatibleOnly={compatible} busy={busy || disabled}
          discovered={state.discovery.data?.candidates ?? []} onAdopt={pin => state.adopt.mutate({ pin, draft })} />
        {state.discovery.isFetching && <p className="small" role="status">{t("hf_loading")}</p>}
        {state.adopt.isPending && <p className="small" role="status">{t("hf_checking_file")}</p>}
        {(state.discovery.isError || !!state.discovery.data?.unavailable_repositories.length) &&
          <div className="model-online-status"><span className="small" role="status">{t("hf_metadata_unavailable")}</span>
            <button type="button" className="sek" disabled={busy || disabled || state.discovery.isFetching} onClick={() => void state.discovery.refetch()}>{t("settings_retry")}</button>
          </div>}
        {state.adopt.error && <div className="model-online-status">
          <span className="setup-error" role="alert">{t(state.adopt.error.message)}</span>
          {state.adopt.error.message === "hf_model_changed" && <button type="button" className="sek" disabled={busy || disabled || state.discovery.isFetching} onClick={() => {
            state.adopt.reset();
            void state.discovery.refetch();
          }}>{t("settings_retry")}</button>}
        </div>}
        {canApply && <>
          {!verifyOnly && (!selected.allowed || formerStarter) && <div role="status">{!selected.allowed && <p className="small">{t("expert_mode_required")}</p>}{catalog.recommended_profiles.length > 0 && <button type="button" className="sek" disabled={busy} onClick={() => state.setDraft(catalog.recommended_profiles.find(item => item.synthesis === draft.synthesis) || catalog.recommended_profiles[0])}>{t("expert_use_recommended")}</button>}{!selected.allowed && onOpenSettings && <button type="button" className="sek" onClick={onOpenSettings}>{t("expert_settings")}</button>}</div>}
          {!metadata && !catalog.expert_mode && !catalog.recommended_profiles.length && <p className="setup-error" role="status">{t("expert_no_recommendation")}</p>}
          {metadata && (manual || missingFiles) && <p className="small">{t("provider_model_folder")} <code>{catalog.models_dir}</code></p>}
          {yue2 && !selected.verified && <p className="small">{t("yue2_local_import")}</p>}
          {metadata && !yue2 && !manual && missingFiles && <p className="small">{t("provider_download_import_hint", t("provider_refresh_files"), t(verifyLabel))}</p>}
          {metadata && missingFiles && <button type="button" className="sek" disabled={busy || disabled || state.catalog.isFetching} onClick={() => void state.catalog.refetch()}>{t("provider_refresh_files")}</button>}
        </>}
      </section>
      {showTitleModel && <VisionModelCard catalog={catalog} disabled={disabled || busy} />}
      {showTitleModel && catalog.expert_mode && !metadata && <TitleModelCard catalog={catalog} disabled={disabled || busy} onDownload={() => state.title.mutate()} />}
      {metadata && <ModelProfileDetails profile={metadata} bytes={bytes} total={selected.models.reduce((total, file) => total + file.estimated_bytes, 0)} folder={evaluation && !canInstall && !verifyOnly ? catalog.models_dir : undefined} />}
      {selected.models.length > 0 && <ModelProfileFiles selected={selected} />}
      <LoraManager catalog={catalog} selection={draft} disabled={disabled || busy} />
      <details className="model-picker-disclosure">
        <summary>{t("desktop_hardware")}</summary>
        <div className="model-hardware-summary">
          <span>{catalog.hardware.gpu} · RAM {bytes(catalog.hardware.ram_bytes)}{catalog.hardware.vram_bytes ? ` · VRAM ${bytes(catalog.hardware.vram_bytes)}` : ""}</span>
          {catalog.hardware.integrated_gpu && <p className="small">{t("integrated_gpu_hint")}</p>}
          <p className="small">{t("picker_memory_hint")}</p>
          {catalog.expert_mode && !metadata && <>
            <div className="model-step-row">
              <span className="small">{selected.steps ? `${t("iterations")}: ${selected.steps}` : ""}</span>
              <button type="button" className="sek" disabled={disabled || busy || loadingSteps || !selected.allowed || !selected.valid || !onRecommendedSteps} onClick={() => void recommendedSteps()}>{t("picker_steps")}</button>
            </div>
            <p className="small">{t("picker_sampling_hint")}</p>
          </>}
        </div>
      </details>
    </ModelBrowser>}
    {failure && (!catalog || !draft || !selected) && <p className="setup-error" role="alert">{modelErrorText(failure, t)}</p>}
  </section>;
}
