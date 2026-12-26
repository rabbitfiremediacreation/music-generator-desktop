import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, useSyncExternalStore, type ReactNode, type RefObject } from "react";
import { useIsMutating } from "@tanstack/react-query";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { confirm } from "@tauri-apps/plugin-dialog";
import { backend } from "../backend";
import { desktopBranding } from "../build-branding";
import { currentTitlebarDesign, subscribeTitlebarDesign } from "../titlebar-design";
import { ChordSheetDialog, type OpenChordSheet } from "../flash/chord-sheet/ChordSheetDialog";
import type { ModelSelection } from "../types";
import { UiModeSwitch } from "../easy/UiModeSwitch";
import type { UiMode } from "../easy/ui-mode";
import { ComputeStatus } from "./ComputeStatus";
import { ActivityStatus } from "./ActivityStatus";
import { useI18n } from "./i18n";
import { useDraftGuard } from "./useDraftGuard";

const mixerDraft = { title: "stem_unsaved", question: "stem_discard_mix_confirm", discard: "stem_discard_mix" };
const sheetDraft = { title: "chord_sheet", question: "chord_sheet_discard_confirm", discard: "chord_sheet_discard" };

type StudioControls = { selection: ModelSelection | null; inert: boolean; uiMode: UiMode; onUiMode: (mode: UiMode) => void };
const DesktopContext = createContext<{
  closingAccepted: boolean;
  registerFlush: (flush: () => Promise<void>) => void;
  setStudioControls: (controls?: StudioControls) => void;
  setMixerDirty: (dirty: boolean) => void;
  leaveMixer: (action: (discarded: boolean) => void) => void;
  openChordSheet: (sheet: OpenChordSheet) => void;
} | null>(null);

/** Keep the window chrome and native close handlers mounted during route failures. */
export function DesktopFrame({ children }: { children: ReactNode }) {
  const flush = useRef<() => Promise<void>>(async () => {});
  const busy = useIsMutating({ predicate: mutation => ["setup", "models", "import"].includes(String(mutation.options.mutationKey?.[0])) }) > 0;
  const { setDirty: setMixerDirty, confirmDiscard, leave: leaveMixer } = useDraftGuard(mixerDraft);
  /** The sheet belongs to the window, so a changing library cannot take unsaved corrections away. */
  const [chordSheet, openChordSheet] = useState<OpenChordSheet>(), sheet = useDraftGuard(sheetDraft);
  const mayClose = useCallback(async () => await sheet.confirmDiscard() && await confirmDiscard(), [sheet, confirmDiscard]);
  const { requestClose, closingAccepted } = useDesktop(busy, flush, mayClose);
  const [studioControls, setStudioControls] = useState<StudioControls>();
  const registerFlush = useCallback((next: () => Promise<void>) => { flush.current = next; }, []);
  const value = useMemo(() => ({ closingAccepted, setStudioControls, registerFlush, setMixerDirty, leaveMixer, openChordSheet }),
    [closingAccepted, registerFlush, setMixerDirty, leaveMixer]);
  return <DesktopContext.Provider value={value}>
    <WindowBar onClose={requestClose} studioControls={studioControls}/>
    <div className="glow" aria-hidden="true"/>
    {children}
    {chordSheet && <ChordSheetDialog {...chordSheet} draft={sheet} onClose={() => openChordSheet(undefined)} />}
  </DesktopContext.Provider>;
}

export function useDesktopFrame() {
  return useContext(DesktopContext)!;
}

export function useDesktop(busy:boolean, flush:RefObject<()=>Promise<void>>, confirmDiscard:()=>Promise<boolean>) {
  const {t}=useI18n(), closing=useRef(false), currentBusy=useRef(busy);currentBusy.current=busy;
  const [closingAccepted,setClosingAccepted]=useState(false);
  const requestClose=useCallback(async()=>{
    if(closing.current)return;closing.current=true;
    try{
      const queue=await backend.queue().catch(()=>null);
      const hasActiveWork = currentBusy.current || queue?.active || queue?.queued || queue?.running.length;
      if (hasActiveWork && !await confirm(t("desktop_close_busy"), {
        title: "Music Generator",
        kind: "warning",
        okLabel: t("desktop_quit"),
        cancelLabel: t("cancel"),
      })) return;
      if(!await confirmDiscard())return;
      setClosingAccepted(true);
      await flush.current();await backend.exit();
    }finally{closing.current=false;setClosingAccepted(false);}
  },[t,flush,confirmDiscard]);
  const close=useRef(requestClose);close.current=requestClose;
  useEffect(()=>{
    if(navigator.userAgent.includes("Macintosh"))document.documentElement.dataset.platform="macos";
    let stopped=false;const offs:(()=>void)[]=[];
    const attach=async(registration:Promise<()=>void>)=>{const off=await registration;if(stopped)off();else offs.push(off);};
    const report=(error:unknown)=>{console.error(error);};
    void attach(getCurrentWindow().onCloseRequested(event=>{event.preventDefault();void close.current().catch(report);})).catch(report);
    void attach(listen("request-exit",()=>{void close.current().catch(report);})).catch(report);
    return()=>{stopped=true;offs.forEach(off=>off());};
  },[]);
  return {requestClose,closingAccepted};
}

export function WindowBar({onClose,studioControls}:{onClose:()=>Promise<void>;studioControls?:StudioControls}){
  const {t}=useI18n();
  const choice = useSyncExternalStore(subscribeTitlebarDesign, currentTitlebarDesign);
  const design = choice === "auto" ? desktopBranding?.id : choice === "classic" ? undefined : choice;
  return <header className="titlebar" data-titlebar-design={design}>
    <span data-tauri-drag-region className="titlebar-name">
      {design ? <img src={`/branding/${design}.svg`} width="18" height="18" alt="" /> : <>♫ &nbsp; </>}
      Music Generator{desktopBranding && ` · ${desktopBranding.label}`}
    </span>
    <ActivityStatus className="titlebar-activity-status" showGeneration />
    {studioControls&&<div className="titlebar-tools" inert={studioControls.inert}>
      <ComputeStatus selection={studioControls.selection}/>
      <UiModeSwitch mode={studioControls.uiMode} onChange={studioControls.onUiMode}/>
    </div>}
    <nav aria-label="Music Generator">
    <button id="windowMinimize" aria-label={t("desktop_minimize")} onClick={()=>{void getCurrentWindow().minimize();}}>−</button>
    <button id="windowMaximize" aria-label={t("desktop_maximize")} onClick={()=>{void getCurrentWindow().toggleMaximize();}}>□</button>
    <button id="windowClose" aria-label={t("desktop_close")} onClick={()=>{void onClose();}}>×</button>
  </nav></header>;
}
