import { useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { useIsMutating, useQuery } from "@tanstack/react-query";
import { pathErrorText } from "../../path-dialogs";
import { modelErrorText } from "../../expert-mode";
import type { InstalledBuild } from "../../types";
import { FlashEngineSettings } from "../../flash/FlashEngineSettings";
import { settingsPageNeeds } from "../../model-guidance";
import { useI18n } from "../i18n";
import { settingsQuery } from "../data";
import { NeedBadge } from "../models/NeedBadge";
import { useSettingsDraft } from "./useSettingsDraft";
import { PhoneAccessField } from "./PhoneAccessField";
import { McpSettings } from "./McpSettings";
import { SettingsNavigation, settingsGroups, type SettingsPage } from "./SettingsNavigation";
import { GeneralSettings } from "./GeneralSettings";
import { GenerationSettings } from "./GenerationSettings";
import { CoverArtSettings } from "./CoverArtSettings";
import { ModelsSettings, type SettingsModelManager } from "./ModelsSettings";
import { TextModelsSettings } from "./TextModelsSettings";
import { EnginesSettings } from "./EnginesSettings";
import { StemModelsSettings } from "./StemModelsSettings";
import { LibrarySettings } from "./LibrarySettings";
import { AppearanceSettings } from "./AppearanceSettings";
import { LabsSettings } from "./LabsSettings";
import { AboutSettings } from "./AboutSettings";
import { ReportSettings } from "./ReportSettings";
import "./settings.css";

export interface SettingsDialogProps {
  open: boolean; onClose: () => void; onBusyChange: (busy: boolean) => void;
  modelManager: SettingsModelManager; onMoveLibrary: () => void;
  build: InstalledBuild;
  platform: string;
  pageRequest?: { page: SettingsPage };
  layout: "auto" | "stack" | "side"; onLayoutChange: (value: "auto" | "stack" | "side") => void;
}

export function SettingsDialog(props: SettingsDialogProps) {
  const { t } = useI18n();
  const state = useSettingsDraft(props.open, props.onClose, props.onBusyChange);
  const modelBusy = useIsMutating({ mutationKey: ["models"] }) > 0;
  const dialog = useRef<HTMLDialogElement>(null);
  const content = useRef<HTMLDivElement>(null);
  const backdropPress = useRef(false);
  const [page, setPage] = useState<SettingsPage>("generation");
  const coverArtInstalled = useQuery({ ...settingsQuery(), enabled: props.open && page === "cover_art" }).data?.cover_art_installed;
  const [mcpSaving, setMcpSaving] = useState(false);
  const [pathError, setPathError] = useState<unknown>();
  const { draft, loading, saving, pending, status, failure } = state;
  useEffect(() => {
    if (props.open && !dialog.current?.open) {
      setPathError(undefined);
      dialog.current?.showModal();
    }
    if (!props.open && dialog.current?.open) dialog.current?.close();
  }, [props.open]);
  useEffect(() => {
    if (!props.open) return;
    setPage(props.pageRequest?.page ?? "generation");
    if (content.current) content.current.scrollTop = 0;
  }, [props.open, props.pageRequest]);
  if (!props.open) return null;
  const navigate = (action: () => void) => { props.onClose(); action(); };
  const error = failure ?? pathError;
  const errorText = error instanceof Error && ["mp3_failed", "audio_export_format_unavailable"].includes(error.message) ? t(error.message) : error ? pathErrorText(modelErrorText(error, t)) : "";
  const outside = (x: number, y: number) => {
    const bounds = dialog.current!.getBoundingClientRect();
    return x < bounds.left || x > bounds.right || y < bounds.top || y > bounds.bottom;
  };
  const busy = saving || mcpSaving;
  const need = settingsPageNeeds[page];
  const dismiss = () => { if (!busy) props.onClose(); };
  const selectPage = (value: SettingsPage) => {
    setPage(value);
    if (content.current) content.current.scrollTop = 0;
  };
  return <dialog ref={dialog} id="settingsDlg" aria-labelledby="settingsHeading"
    onCancel={event => { event.preventDefault(); dismiss(); }}
    onKeyDown={event => { if (event.key === "Escape") { event.preventDefault(); event.stopPropagation(); dismiss(); } }}
    onPointerDown={event => { backdropPress.current = event.target === event.currentTarget && outside(event.clientX, event.clientY); }}
    onClick={event => {
      const startedOutside = backdropPress.current; backdropPress.current = false;
      if (startedOutside && event.target === event.currentTarget && outside(event.clientX, event.clientY)) { event.preventDefault(); dismiss(); }
    }}>
    <form id="settingsForm" aria-busy={busy || pending || modelBusy}
      onInvalidCapture={event => {
        // Reveal invalid controls on other pages before native validation focuses them.
        const panel = (event.target as HTMLElement).closest<HTMLElement>("[data-settings-page]");
        if (panel) flushSync(() => selectPage(panel.dataset.settingsPage as SettingsPage));
      }}
      onSubmit={event => { event.preventDefault(); if (!busy && !modelBusy) void state.submit(); }}>
      <SettingsNavigation page={page} onChange={selectPage} disabled={busy} />
      <div className="settings-main">
        <header className="settings-page-header">
          <div><h3 id="settingsPageHeading">{t(`settings_page_${page}`)}</h3><p>{need && <><NeedBadge need={need} />{" "}</>}{t(`settings_description_${page}`)}</p></div>
          <div className="settings-close-wrap"><button type="button" className="settings-close" aria-label={t("desktop_close")} disabled={busy} onClick={dismiss}>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true"><path d="m6 6 12 12M6 18 18 6" /></svg>
          </button><span aria-hidden="true">ESC</span></div>
        </header>
        <div className="settings-content" ref={content}>
          <p id="settingsStatus" className="small" role="status" aria-live="polite">{status && t(status)}</p>
          {status === "settings_load_failed" && <button type="button" className="sek" onClick={() => void state.load()}>{t("settings_retry")}</button>}
          {settingsGroups.flatMap(group => group.pages).map(value => <section key={value} id={`settings-${value}`} data-settings-page={value} hidden={page !== value} aria-labelledby="settingsPageHeading">
            {value === "phone" ? <PhoneAccessField provider={draft?.model_provider} /> : value === "report" ? <ReportSettings active={page === "report"} onError={setPathError} /> : <fieldset className="settings-fields" disabled={busy || (value !== "appearance" && (loading || !draft))}>
              {value === "general" && page === "general" && <GeneralSettings state={state} modelBusy={modelBusy} />}
              {value === "generation" && <GenerationSettings state={state} onCoverModels={() => selectPage("cover_art")} />}
              {value === "models" && <ModelsSettings state={state} active={page === "models"} manager={props.modelManager}
                onOpenEngines={() => selectPage("engines")} onOpenExpertSettings={() => selectPage("general")} />}
              {value === "engines" && page === "engines" && <>
                <EnginesSettings onOpenModels={() => selectPage("models")} />
                {draft && <FlashEngineSettings settings={draft} onChange={state.change} />}
              </>}
              {value === "llm" && page === "llm" && <TextModelsSettings state={state} manager={props.modelManager} />}
              {value === "cover_art" && page === "cover_art" && <CoverArtSettings supported={draft?.cover_art_supported} installed={coverArtInstalled} />}
              {value === "stems" && <StemModelsSettings active={page === "stems"} engine={draft?.stem_engine}
                onEngineChange={stem_engine => state.change({ stem_engine })} onOpenEngines={() => selectPage("engines")} />}
              {value === "library" && <LibrarySettings state={state} onMoveLibrary={() => navigate(props.onMoveLibrary)} />}
              {value === "appearance" && <AppearanceSettings layout={props.layout} onLayoutChange={props.onLayoutChange} />}
              {value === "labs" && <LabsSettings state={state} platform={props.platform} />}
              {value === "mcp" && <McpSettings provider={draft?.model_provider} onBusyChange={setMcpSaving} />}
              {value === "about" && <AboutSettings state={state} build={props.build} onError={setPathError} />}
            </fieldset>}
          </section>)}
        </div>
        <footer className={`settings-footer${state.dirty ? " has-changes" : ""}`}>
          <div className="settings-save-status">
            {saving ? <p role="status">{t("settings_saving")}</p> : state.dirty && <p role="status">{t("settings_unsaved")}</p>}
            {errorText && <p role="alert" className="small err">{t("error")}: {errorText}</p>}
          </div>
          <div className="submit"><button type="button" className="sek" disabled={busy} onClick={props.onClose}>{t("cancel")}</button><button type="submit" className="aktion" disabled={loading || !draft || pending || busy || modelBusy}>{t("save")}</button></div>
        </footer>
      </div>
    </form>
  </dialog>;
}
