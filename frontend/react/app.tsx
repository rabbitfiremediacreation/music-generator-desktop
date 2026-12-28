import { createContext, useCallback, useContext, useEffect, useRef, useState } from "react";
import { QueryClient, QueryClientProvider, useIsMutating, useQuery, useQueryClient } from "@tanstack/react-query";
import { createHashHistory, createRootRouteWithContext, createRoute, createRouter, Outlet, redirect, RouterProvider, useNavigate, useRouterState, type RouterHistory } from "@tanstack/react-router";
import { invoke } from "@tauri-apps/api/core";
import { waitForPaint } from "../startup-paint";
import { selectionFromSettings } from "../creator-models";
import { allowedProfiles, modelAllowed } from "../expert-mode";
import type { StemJob } from "../stems";
import type { Bootstrap, ModelSelection, ReuseFocus, Song } from "../types";
import { I18nProvider, useI18n } from "./i18n";
import { bootstrapQuery, startupAttempt, queryKeys, settingsQuery } from "./data";
import { EventBridge } from "./events";
import { DesktopFrame, useDesktopFrame } from "./desktop";
import { AppFailureProvider, RegionBoundary, RouteFailure, useAppFailures } from "./app-failures";
import { FlashSections } from "../flash/FlashSections";
import { BrandHeader, Header } from "./Header";
import { NewSongButton } from "./generation/NewSongButton";
import { useReferenceAudio } from "./audio/useReferenceAudio";
import { Library } from "./library/Library";
import { useLibraryVersion } from "../mastering/useLibraryVersion";
import { Player, PlayerProvider, usePlayer } from "./player";
import { GenerationAdmissionProvider } from "./generation/admission";
import { GenerationForm } from "./generation/GenerationForm";
import { RemixForm } from "./generation/RemixForm";
import { useRemixModels } from "./generation/remix-models";
import { WorkspaceNavigation, type WorkspaceMode } from "./WorkspaceNavigation";
import { ForestSparkles } from "./ForestSparkles";
import { ObserverScene } from "./observer/ObserverScene";
import { CyberScene } from "./cybertek/CyberScene";
import { QueueView } from "./QueueView";
import { TrainingView } from "../training/TrainingView";
import { ModelControls } from "./models/ModelControls";
import { ModelPickerBar } from "./models/ModelPickerBar";
import { SetupScreen } from "./setup/SetupScreen";
import { SettingsDialog } from "./settings/SettingsDialog";
import type { SettingsPage } from "./settings/SettingsNavigation";
import { focusStudioArea, useAppMenu } from "./useAppMenu";
import { StemStudio, type StemStudioRequest } from "./stems/StemStudio";
import { StemMixer } from "./stems/StemMixer";
import { SongMixer } from "./stems/SongMixer";
import { ImportDialog } from "./import/ImportDialog";
import { ErrorState, LoadingState } from "./ui";
import { EasyStudio, focusEasyArea } from "../easy/EasyStudio";
import type { UiMode } from "../easy/ui-mode";
import { useEasyModel } from "../easy/useEasyModel";
import { readPreference, storePreference } from "./preferences";

type Layout="auto"|"stack"|"side";
const SceneContext=createContext<{bootstrap:Bootstrap;complete:(mode?:UiMode)=>void;back:()=>void;ready:()=>void;importLibrary:(target:string,done:(songsDir:string)=>void)=>void}|null>(null);
const rootRoute=createRootRouteWithContext<{client:QueryClient}>()({
  beforeLoad:async({context})=>({bootstrap:await context.client.ensureQueryData(bootstrapQuery(startupAttempt(context.client)))}),
  component:DesktopShell,errorComponent:RouteFailure,pendingComponent:LoadingState,
});
const indexRoute=createRoute({getParentRoute:()=>rootRoute,path:"/",beforeLoad:({context})=>{throw redirect({to:context.bootstrap.needs_setup?"/setup":"/studio",replace:true});}});
const setupRoute=createRoute({getParentRoute:()=>rootRoute,path:"/setup",component:SetupScene});
const studioRoute=createRoute({getParentRoute:()=>rootRoute,path:"/studio",beforeLoad:({context})=>{if(context.bootstrap.needs_setup)throw redirect({to:"/setup",replace:true});},component:()=>null});
const routeTree=rootRoute.addChildren([indexRoute,setupRoute,studioRoute]);
export function createAppRouter(client:QueryClient,history:RouterHistory=createHashHistory()){
  return createRouter({routeTree,history,context:{client},defaultPreload:false,defaultPendingMs:0});
}
type AppRouter=ReturnType<typeof createAppRouter>;
declare module "@tanstack/react-router"{interface Register{router:AppRouter}}
export function DesktopApp({client,router,initiallyStarted}:{client:QueryClient;router:AppRouter;initiallyStarted?:boolean}){
  return <QueryClientProvider client={client}><I18nProvider><AppFailureProvider initiallyStarted={initiallyStarted}><EventBridge><PlayerProvider>
    <DesktopFrame><RouterProvider router={router}/></DesktopFrame>
  </PlayerProvider></EventBridge></AppFailureProvider></I18nProvider></QueryClientProvider>;
}
function SetupScene(){const scene=useContext(SceneContext)!;return <SetupScreen bootstrap={scene.bootstrap} onComplete={scene.complete} onBack={scene.bootstrap.needs_setup?undefined:scene.back} onReady={scene.ready} onImport={scene.importLibrary}/>;}

/** Route changes preserve the workspace; only a completed setup replaces active model defaults. */
function DesktopShell(){
  const {t}=useI18n();
  const { song: currentSong } = usePlayer();
  useLibraryVersion();
  const client=useQueryClient(),navigate=useNavigate(),path=useRouterState({select:state=>state.location.pathname});
  const { report, markStarted, isStarted } = useAppFailures();
  const { closingAccepted, registerFlush, setStudioControls, setMixerDirty, leaveMixer } = useDesktopFrame();
  const bootstrap=useQuery(bootstrapQuery(startupAttempt(client))).data!;
  const settings=useQuery(settingsQuery());
  const [selection,setSelection]=useState<ModelSelection|null>(null),[layout,setLayout]=useState<Layout>(()=>{const value=readPreference("desktop_layout","auto");return value==="stack"||value==="side"?value:"auto";});
  const reference=useReferenceAudio(selection);
  const [folder,setFolder]=useState(()=>readPreference("folder","")),[settingsOpen,setSettingsOpen]=useState(false),[settingsBusy,setSettingsBusy]=useState(false);
  const [settingsFailed, setSettingsFailed] = useState(false);
  const [settingsPage,setSettingsPage]=useState<{page:SettingsPage}>({page:"generation"}),[requestedModel,setRequestedModel]=useState<ModelSelection|null>(null);
  const [reuse,setReuse]=useState<{song:Song;revision:number;focus?:ReuseFocus}>(),[analysis,setAnalysis]=useState<{values:Record<string,unknown>;microphone:boolean;revision:number}>(),[recommendedSteps,setRecommendedSteps]=useState<{steps:number;revision:number}>();
  const [mode, setMode] = useState<WorkspaceMode>("create");
  const [trainingOpened, setTrainingOpened] = useState(false);
  const [uiMode, setUiMode] = useState<UiMode>(() => readPreference("desktop_ui_mode", "advanced") === "easy" ? "easy" : "advanced");
  const [easyOpened, setEasyOpened] = useState(uiMode === "easy");
  const [remixSource, setRemixSource] = useState<{ song: Song; revision: number; action?: "extend" | "reuse" }>();
  const [remixChoice, setRemixChoice] = useState<ModelSelection>();
  const [stemStudio,setStemStudio] = useState<StemStudioRequest | null>(null);
  const [mixerJob,setMixerJob] = useState<StemJob | null>(null);
  const [mixSong, setMixSong] = useState<Song | null>(null);
  const [mixerPreview,setMixerPreview] = useState<StemJob | null>(null);
  const [mixerSeparation,setMixerSeparation] = useState<StemStudioRequest | null>(null);
  const [importState,setImportState]=useState<{mode:"import"|"move";target:string;done?:(songsDir:string)=>void}|null>(null);
  const [setupReady,setSetupReady]=useState(false),[libraryReady,setLibraryReady]=useState(false),[formReady,setFormReady]=useState(false),[modelsReady,setModelsReady]=useState(false);
  const [startupComplete,setStartupComplete]=useState(isStarted);
  const reported=useRef(false);
  const intentRevision=useRef(0);
  const pendingArea = useRef<"creator" | "library" | undefined>(undefined);
  const studio=path==="/studio";
  const easy = uiMode === "easy";
  const easyModel = useEasyModel(easyOpened, bootstrap.recommended_profiles);
  const training = settings.data?.labs_training === true;
  const activeMode = stemStudio && mixerJob ? "mix" : mode === "training" && !training ? "create" : mode;
  const mixVisible = studio && activeMode === "mix";
  const queueVisible = studio && activeMode === "queue";
  const trainingVisible = studio && activeMode === "training";
  const originalMixVisible = mixVisible && !mixerJob && !mixerPreview;
  const blockingOperations=useIsMutating({predicate:mutation=>["setup","import"].includes(String(mutation.options.mutationKey?.[0]))});
  const studioVisible = studio && !mixVisible && !queueVisible && !trainingVisible;
  const settingsModal = settingsOpen && !settingsFailed;
  const blocked = settingsModal || settingsBusy || !studioVisible || importState !== null || blockingOperations > 0;
  const closeSettings = useCallback(() => { setSettingsOpen(false); setSettingsFailed(false); }, []);
  const openSettings=useCallback((page:SettingsPage="generation",requested:ModelSelection|null=null)=>{if(settingsOpen)return;setSettingsPage({page});setRequestedModel(requested);setSettingsOpen(true);},[settingsOpen]);
  const openModelSettings=useCallback((next?:ModelSelection|null)=>openSettings("models",next??null),[openSettings]);
  const changeMode = useCallback((next: WorkspaceMode, discarded = false) => {
    setMode(next);
    if (next === "training") setTrainingOpened(true);
    if (discarded) setMixerJob(null);
    setStemStudio(null);
    setMixerSeparation(null);
    setMixerPreview(null);
  }, []);
  function navigateWorkspace(next: WorkspaceMode) {
    const replacesProject = next === "mix" && currentSong && mixerJob?.source.song_id !== currentSong.id;
    const navigate = (discarded: boolean) => {
      if (next === "mix") setMixSong(currentSong);
      if (replacesProject) setMixerJob(null);
      changeMode(next, discarded);
    };
    if (next === "mix" && !replacesProject) navigate(false);
    else leaveMixer(navigate);
  }
  const openMixerProject = useCallback((job: StemJob) => {
    if (job.id === mixerJob?.id) setMixerJob(job);
    else leaveMixer(() => setMixerJob(job));
  }, [leaveMixer, mixerJob?.id]);
  /** Leaves the mixer for the Mix project list; a mixer opened from the library's separation dialog returns to the library instead. */
  function showMixProjects() {
    leaveMixer(() => {
      setMixSong(null);
      setMixerJob(null);
      setStemStudio(null);
    });
  }
  function closeMixer() {
    leaveMixer(() => {
      setMixSong(null);
      setMixerJob(null);
      changeMode("create");
    });
  }
  const changeUiMode = useCallback((next: UiMode) => leaveMixer(discarded => {
    changeMode("create", discarded);
    if (next === "easy") setEasyOpened(true);
    setUiMode(next);
    storePreference("desktop_ui_mode", next);
  }), [changeMode, leaveMixer]);
  const focusArea = useCallback((area: "creator" | "library") => {
    if (easy) focusEasyArea(area);
    else if (activeMode === "mix" || activeMode === "queue" || activeMode === "training" || (activeMode === "remix" && area === "creator")) {
      leaveMixer(discarded => {
        pendingArea.current = area;
        changeMode("create", discarded);
      });
    } else {
      focusStudioArea(area);
    }
  }, [activeMode, changeMode, easy, leaveMixer]);
  useAppMenu({
    macos: bootstrap.hardware.platform === "macos",
    ready: startupComplete && !closingAccepted && importState === null,
    studio: studio && blockingOperations === 0,
    settingsOpen: settingsModal,
    onFocusArea: focusArea,
    onSettings: page => {
      if (settingsOpen && page) setSettingsPage({page});
      else openSettings(page);
    },
  });
  const setFolderChoice=useCallback((value:string)=>{setFolder(value);storePreference("folder",value);},[]);
  const setLayoutChoice=useCallback((value:Layout)=>{setLayout(value);storePreference("desktop_layout",value);},[]);
  const reloadLibrary = () => {
    void client.resetQueries({ queryKey: queryKeys.songs(), type: "inactive" });
    void client.resetQueries({ queryKey: queryKeys.folders, type: "inactive" });
  };
  const reloadStemProjects = () => {
    void client.resetQueries({ queryKey: ["stem-jobs"], type: "inactive" });
  };
  const selectModel=useCallback((next:ModelSelection)=>{intentRevision.current++;setSelection(next);},[]);
  const acceptSettingsModel=useCallback((next:ModelSelection,before:number)=>{
    if(intentRevision.current!==before)return;
    intentRevision.current++;
    if(activeMode==="remix"&&next.provider==="ace-step")setRemixChoice(next);
    else setSelection(next);
    setRequestedModel(null);
  },[activeMode]);
  const libraryInitialized=useCallback(()=>setLibraryReady(true),[]),formInitialized=useCallback(()=>setFormReady(true),[]),modelsInitialized=useCallback(()=>setModelsReady(true),[]),setupInitialized=useCallback(()=>setSetupReady(true),[]);
  const libraryFailed=useCallback((error:unknown)=>{if(!reported.current && !isStarted())report("library",error);},[isStarted,report]);
  function remixSong(song: Song, action?: "extend" | "reuse") {
    if (action && song.params.model_selection?.provider === "ace-step") setRemixChoice(song.params.model_selection);
    setRemixSource({ song, revision: ++intentRevision.current, action });
    changeMode("remix");
  }
  const back=useCallback(()=>{void navigate({to:"/studio"});},[navigate]);
  const manage=useCallback(()=>leaveMixer(discarded=>{
    if(discarded)changeMode("create",true);
    closeSettings();void navigate({to:"/setup"});
  }),[changeMode,closeSettings,leaveMixer,navigate]);
  const importLibrary=useCallback((target:string,done:(songsDir:string)=>void)=>setImportState({mode:"import",target,done}),[]);
  const complete=useCallback((mode?:UiMode)=>{void(async()=>{
    const saved=await client.fetchQuery({...settingsQuery(),staleTime:0});
    setReuse(undefined);
    setSelection(selectionFromSettings(saved));
    client.setQueryData<Bootstrap>(queryKeys.bootstrap,old=>old?{...old,needs_setup:false,settings:saved}:old);
    if(mode)changeUiMode(mode);
    await navigate({to:"/studio"});
  })().catch(error => report("setup", error));},[changeUiMode,client,navigate,report]);
  useEffect(()=>{
    if(reported.current||isStarted()||!(studio?libraryReady&&formReady&&modelsReady:setupReady))return;
    reported.current=true;
    void (async () => {
      const attempt = startupAttempt(client);
      await invoke("startup_show_main", { attempt });
      await waitForPaint();
      await invoke("startup_complete", { attempt });
      markStarted();
      setStartupComplete(true);
    })().catch(error => report("workspace", error));
  },[studio,libraryReady,formReady,modelsReady,setupReady,client,report,markStarted,isStarted]);
  useEffect(()=>{
    if(!studio||!libraryReady||!formReady||!modelsReady)return;
    const frame=requestAnimationFrame(()=>document.querySelector<HTMLInputElement>('#genForm input[name="title"]')?.focus({preventScroll:true}));
    return()=>cancelAnimationFrame(frame);
  },[studio,libraryReady,formReady,modelsReady]);
  useEffect(()=>{
    if (activeMode === "create" && pendingArea.current) {
      focusStudioArea(pendingArea.current);
      pendingArea.current = undefined;
    }
  }, [activeMode]);
  useEffect(()=>{
    if(!studio)return;
    const keyboard = (event: KeyboardEvent) => {
      if (!event.altKey || event.ctrlKey || event.metaKey || document.querySelector("dialog[open]")) return;
      const area = event.code === "KeyB" ? "library" : event.code === "KeyN" ? "creator" : null;
      if (area) { event.preventDefault(); focusArea(area); }
    };
    document.addEventListener("keydown",keyboard);return()=>document.removeEventListener("keydown",keyboard);
  },[studio,focusArea]);
  const preferences = settings.data ?? bootstrap.settings;
  const allowed = modelAllowed(selection ?? undefined, preferences.expert_mode, allowedProfiles(preferences.recommended_profiles ? preferences : bootstrap));
  const remixModels = useRemixModels(studio && activeMode === "remix", remixChoice, selection, preferences);
  const remixSelection = remixModels.selection;
  const currentSelection = activeMode === "remix" ? remixSelection ?? null : selection;
  const statusSelection = easy ? easyModel.model?.selection ?? null : currentSelection;
  useEffect(() => {
    setStudioControls(studio ? { selection: statusSelection, inert: closingAccepted, uiMode, onUiMode: changeUiMode } : undefined);
    return () => setStudioControls(undefined);
  }, [studio, statusSelection, closingAccepted, uiMode, changeUiMode, setStudioControls]);
  return <GenerationAdmissionProvider settingsBlocked={blocked}>
    <SceneContext.Provider value={{bootstrap:{...bootstrap,settings:settings.data??bootstrap.settings},complete,back,ready:setupInitialized,importLibrary}}><Outlet/></SceneContext.Provider>
    <RegionBoundary area="settings" resetKey={settingsOpen} onError={() => setSettingsFailed(true)}
      onRetry={() => setSettingsFailed(false)} onDismiss={settingsOpen ? closeSettings : undefined}>
      <SettingsDialog open={settingsOpen} pageRequest={settingsPage} onClose={closeSettings} onBusyChange={setSettingsBusy} build={bootstrap.installed_build} platform={bootstrap.hardware.platform} modelManager={{selection:requestedModel??currentSelection,currentSelection,selectionRevision:intentRevision.current,onUse:acceptSettingsModel,onManage:manage,onRecommendedSteps:steps=>setRecommendedSteps({steps,revision:++intentRevision.current})}} onMoveLibrary={()=>setImportState({mode:"move",target:settings.data?.songs_dir??bootstrap.settings.songs_dir})} layout={layout} onLayoutChange={setLayoutChoice}/>
    </RegionBoundary>
    {!bootstrap.needs_setup && <div className={easy ? "workspace easy" : "workspace"} hidden={!studio} inert={closingAccepted || !studio}>
    {!easy && <WorkspaceNavigation mode={activeMode} active={studio} training={training} onChange={navigateWorkspace} onSettings={()=>openSettings()}/>}
    <div className="workspace-content">
    <ForestSparkles/>
    <CyberScene/>
    <ObserverScene/>
    <main id="studio" hidden={!studioVisible} inert={closingAccepted || !studioVisible}>
      {easyOpened && <div className="wrap easy-studio" hidden={!easy}>
        {easy && <BrandHeader action={easyModel.model && <NewSongButton form="easy-song-form" disabled={blocked || closingAccepted} />}/>}
        <EasyStudio state={easyModel} blocked={blocked || closingAccepted || !easy}/>
      </div>}
      <div className={`wrap ${layout!=="stack"?"side":""}`} hidden={easy}>
        {studio && !easy && mode !== "mix" && <Header selection={selection} reference={reference} brandOnly={mode === "remix"}
          action={mode === "create" && <NewSongButton form="genForm" disabled={blocked || closingAccepted || !formReady} />}
          blocked={blocked||closingAccepted} onAnalysis={(values,microphone)=>setAnalysis({values,microphone,revision:++intentRevision.current})}/>}
        <section className="card generation-card min-h-0" aria-labelledby="genHeading" hidden={mode !== "create"}>
          <h2 id="genHeading" className="sr-only">{t("gen_heading")}</h2>
          <ModelControls selection={selection} selectionRevision={reuse?.revision} onSelectionChange={selectModel} onManage={manage} onOpenSettings={openModelSettings} onOpenManager={openModelSettings} onOpenEngines={()=>openSettings("engines")} onOpenExpertSettings={()=>openSettings("general")} onOpenInstalled={section=>openSettings(section==="music"?"models":"llm")} onReady={modelsInitialized}/>
          <GenerationForm selection={selection} reference={reference} onSelectionChange={selectModel} settingsBlocked={blocked||closingAccepted||easy||mode!=="create"} modelAllowed={allowed} folderId={folder} reuse={reuse} analysis={analysis} recommendedSteps={recommendedSteps} onReady={formInitialized} onPreferencesFlush={registerFlush}/>
        </section>
        <section className="card generation-card min-h-0" aria-labelledby="remix-heading" hidden={mode !== "remix"}>
          <h2 id="remix-heading" className="sr-only">{t("workspace_remix")}</h2>
          <ModelPickerBar scope="remix" selection={remixSelection} options={remixModels.options}
            loading={remixModels.loading} disabled={blocked || closingAccepted || mode !== "remix" || !!remixModels.error} allowed
            onChange={value => {
              const next = remixModels.options.find(option => option.value === value);
              if (next) { intentRevision.current++; setRemixChoice(next.selection); }
            }} onManage={() => openModelSettings(remixSelection)} onOpenEngines={()=>openSettings("engines")} />
          {remixModels.error
            ? <ErrorState error={remixModels.error} retry={() => void remixModels.retry()} />
            : !remixSelection && !remixModels.loading && <p className="small" role="status">{t("remix_ace_required")}</p>}
          <RemixForm key={remixSource?.revision} song={remixSource?.action === "reuse" ? undefined : remixSource?.song}
            reuse={remixSource?.action === "reuse" ? remixSource.song : undefined} extend={remixSource?.action === "extend"}
            selection={remixSelection} folder={folder}
            blocked={blocked || closingAccepted || mode !== "remix"}/>
        </section>
        <RegionBoundary area="library" onRetry={reloadLibrary}>
          <Library folder={folder} onFolderChange={setFolderChoice} selection={selection} onReuse={(song,focus)=>{
            if (song.params.remix) return remixSong(song, "reuse");
            setReuse({song,focus,revision:++intentRevision.current});
            changeMode("create");
          }} onRemix={remixSong} onReady={libraryInitialized} onError={libraryFailed} onCoverModels={() => openSettings("llm")} onSeparationModels={() => openSettings("stems")} onModels={openModelSettings} onOpenEngines={() => openSettings("engines")} onStems={request=>leaveMixer(()=>{
            setMixerJob(null);
            setStemStudio(request);
          })}/>
        </RegionBoundary>
      </div><Player mixerOpen={mixVisible}>{!easy && <FlashSections/>}</Player>
    </main>
    {queueVisible && <QueueView onModels={()=>openSettings("models")} onEngines={()=>openSettings("engines")}/>}
    {trainingOpened && <main className="queue-view training-view" aria-labelledby="training-title" hidden={!trainingVisible} inert={closingAccepted || !trainingVisible}>
      <RegionBoundary area="training"><TrainingView active={trainingVisible}/></RegionBoundary>
    </main>}
    {mixSong && <main className="mixer-view" hidden={!originalMixVisible} inert={closingAccepted || !originalMixVisible}>
      <RegionBoundary area="mixer" key={mixSong.id}>
        <SongMixer song={mixSong} active={originalMixVisible} onProject={openMixerProject}
          onBack={showMixProjects} onClose={closeMixer} onSeparate={()=>setMixerSeparation({ song: mixSong })}/>
      </RegionBoundary>
    </main>}
    {originalMixVisible && !mixSong && <main className="mixer-view" inert={closingAccepted}>
      <RegionBoundary area="mixer" onRetry={reloadStemProjects}>
        <StemStudio inline request={{ projects: true }} open close={()=>changeMode("create")} onMixer={openMixerProject}
          onOpenEngines={()=>openSettings("engines")} onOpenModels={()=>openSettings("stems")}/>
      </RegionBoundary>
    </main>}
    {mixerJob&&<main id="stem-mixer-view" className="mixer-view" hidden={!mixVisible || Boolean(mixerPreview)} inert={closingAccepted || !mixVisible || Boolean(mixerPreview)}>
      <RegionBoundary area="mixer" key={mixerJob.id}>
        <StemMixer job={mixerJob} active={mixVisible && !mixerPreview} onBack={showMixProjects}
          onClose={closeMixer} onOpenProject={openMixerProject} onOpenModels={openModelSettings} onOpenEngines={()=>openSettings("engines")}
          onDirtyChange={setMixerDirty}
          onNewSeparation={()=>setMixerSeparation({source:mixerJob.source,folder:mixerJob.request.folder_id??undefined})}/>
      </RegionBoundary>
    </main>}
    {mixVisible&&mixerPreview&&<main className="mixer-view" inert={closingAccepted}>
      <RegionBoundary area="mixer">
        <StemMixer job={mixerPreview} onBack={()=>setMixerPreview(null)} onClose={closeMixer}/>
      </RegionBoundary>
    </main>}
    </div></div>}
    {stemStudio && <RegionBoundary area="mixer" key={stemStudio.song?.id ?? "all-projects"}
      onRetry={reloadStemProjects} onDismiss={() => setStemStudio(null)}>
      <StemStudio request={stemStudio} open={studio&&!mixVisible} close={()=>setStemStudio(null)} onMixer={openMixerProject}
        onOpenEngines={()=>openSettings("engines")} onOpenModels={()=>openSettings("stems")}/>
    </RegionBoundary>}
    {mixerSeparation && <RegionBoundary area="mixer" onRetry={reloadStemProjects} onDismiss={() => setMixerSeparation(null)}>
      <StemStudio request={mixerSeparation} open={mixVisible&&!mixerPreview} openQueuedResult={!mixerJob}
        close={()=>setMixerSeparation(null)} onMixer={job=>{
          if(job.request.preview){setMixerPreview(job);return;}
          leaveMixer(()=>{setMixerSeparation(null);setMixerJob(job);});
        }}
        onOpenEngines={()=>openSettings("engines")} onOpenModels={()=>openSettings("stems")}/>
    </RegionBoundary>}
    {importState&&<ImportDialog open mode={importState.mode} songsDirectory={importState.target} platform={bootstrap.hardware.platform} onClose={()=>setImportState(null)} onImported={directory=>importState.done?.(directory)}/>}
  </GenerationAdmissionProvider>;
}
