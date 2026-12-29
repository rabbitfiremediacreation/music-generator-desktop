import { Channel, convertFileSrc, invoke } from "@tauri-apps/api/core";
import { analysisFilename } from "./analysis-audio";
import type { AudioPermissionPrompt } from "./audio-permission";
import { readBlob } from "./blob-bytes";
import type { MasterEffect } from "./mastering/effect/types";
import type { MasterPlan, Recordings } from "./mastering/live/types";
import type { MasterTrack } from "./mastering/types";
import type { CurveFile, CurveProgress, MasterCurve, MasterOptions, MasterStyle, MasterTreatment } from "./mastering/types";
import type { CoverBatchProgress, ExportRequest, GenerationPolicy, Bootstrap, Filter, Folder, Generation, GenerationFormPreferences, Health, Queue, Settings, SettingsPatch, SetupRequest, SetupResult, Song, TrashedSong, Update, UpdateStream, ModelCatalog, ModelSelection, ImportRequest, ImportPreview, ImportResult, FolderMovePreview, LoraAdapter, LoraSearchResult, LoraSource, LoraSuggestions } from "./types";

async function command<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  try { return await invoke<T>(name, args); }
  catch (error) { throw error instanceof Error ? error : new Error(typeof error === "string" ? error : String(error)); }
}
type TrashMove = "trash" | "restore";
const trashListeners = new Set<(move: TrashMove) => void>();

export function onTrashMove(listener: (move: TrashMove) => void) {
  trashListeners.add(listener);
  return () => trashListeners.delete(listener);
}

/** Notify local listeners only after the backend has moved the song successfully. */
async function moveSong(id: string, move: TrashMove) {
  await command<void>(move === "trash" ? "delete_song" : "restore_song", { id });
  for (const listener of trashListeners) listener(move);
}

const songUrls = (song: Song): Song => ({
  ...song,
  url: song.output_kind !== "midi" && song.path ? convertFileSrc(song.path) : null,
  ...(song.cover_path && { cover_url: convertFileSrc(song.cover_path), cover_thumbnail_url: convertFileSrc(song.id, "cover-thumb") }),
});

async function uploadAudio<T>(route: "analyze" | "remix", file: File, query: URLSearchParams): Promise<T> {
  const url = `${convertFileSrc(route, "audio-analysis")}?${query}`;
  const body = await readBlob(file);
  const response = await fetch(url, { method: "POST", body }).catch(() => { throw new Error("audio_read"); });
  const result = await response.json();
  if (!response.ok) throw new Error(typeof result === "string" ? result : "audio_read");
  return result as T;
}

export const backend = {
  mcpHttpConnection: (url: string) => command<import("./types").McpHttpConnection>("get_mcp_http_connection", { url }),
  mcpSettings: () => command<import("./types").McpSettingsStatus>("get_mcp_settings"),
  saveMcpSettings: (settings: import("./types").McpSettings) => command<import("./types").McpSettingsStatus>("save_mcp_settings", { settings }),
  /** App version, computer, saved settings and recent errors as Markdown, without paths. */
  problemReport: () => command<string>("problem_report"),
  /** Logs and report as a ZIP file chosen in a save dialog; `false` means cancelled. */
  saveProblemLogs: (title: string) => command<boolean>("save_problem_logs", { title }),
  cudaStatus: () => command<import("./types").CudaStatus>("cuda_status"),
  installCuda: () => command<import("./types").CudaStatus>("install_cuda_runtime"),
  dialogDirectory: (current: string | null, remembered: string | null) => command<string>("dialog_directory", { current, remembered }),
  pickAndAnalyzeAudio: (directory: string, title: string, filterName: string, selection: ModelSelection | null, permission: AudioPermissionPrompt, onSelected: (file: { name: string; directory: string }) => void) =>
    command<Record<string, unknown> | null>("pick_and_analyze_audio", { dialog: { directory, title, filterName, permission }, selection, onSelected: new Channel(onSelected) }),
  pickReferenceAudio: (title: string, permission?: AudioPermissionPrompt) =>
    command<{ id: string; name: string } | null>("pick_reference_audio", { title, remix: permission ? true : undefined, permission }),
  uploadRemixReference: async (file: File) => {
    if (!/\.wav$/i.test(file.name)) throw new Error("mulacover_reference_format");
    if (file.size > 120 * 1024 * 1024) throw new Error("remix_source_size");
    return uploadAudio<{ id: string; name: string }>("remix", file, new URLSearchParams({ filename: file.name }));
  },
  pickFolder: (dialog: { title: string; current: string | null; remembered: string | null; persist: boolean }) => command<string | null>("pick_folder", { dialog }),
  bootstrap: (attempt: number) => command<Bootstrap>("bootstrap", { attempt }),
  setup: (request: SetupRequest) => command<SetupResult>("setup_models", { request }),
  setupLibrary: (request: SetupRequest) => command<SetupResult>("setup_library", { request }),
  estimate: (request: SetupRequest) => command<{ missing_bytes: number; engine_bytes?: number; free_bytes: number }>("setup_estimate", { request }),
  cancelSetup: () => command<void>("cancel_setup"),
  enginePackages: () => command<import("./types").EnginePackage[]>("engine_package_status"),
  installEngine: (options: { id: string } | { title: string }) => command<void>("install_engine_package", options),
  removeEngine: (id: string) => command<void>("remove_engine_package", { id }),
  modelCatalog: () => command<ModelCatalog>("model_catalog"),
  modelRuns: () => command<import("./types").ModelRunSummary[]>("model_runs"),
  /** Returns the text to show the user; the backend sends nothing. */
  modelRunReport: (selection: ModelSelection) => command<string>("model_run_report", { selection }),
  huggingFaceTokenStatus: () => command<boolean>("hugging_face_token_status"),
  setHuggingFaceToken: (token: string | null) => command<boolean>("set_hugging_face_token", { token }),
  discoverHuggingFaceModels: () => command<import("./types").HuggingFaceDiscovery>("discover_hugging_face_models"),
  adoptHuggingFaceModel: (pin: import("./types").HuggingFacePin, draft: ModelSelection) =>
    command<ModelSelection>("adopt_hugging_face_model", { pin, draft }),
  downloadTitleModel: () => command<void>("download_title_model"),
  downloadVisionModel: () => command<void>("download_vision_model"),
  disableVisionModel: () => command<void>("disable_vision_model"),
  suggestMusicFromImages: (frames: string[], duration: number | null, requestId: string) =>
    command<{ suggestions: import("./types").MusicSuggestion[] }>("suggest_music_from_images", { request: { frames, duration }, requestId }),
  cancelImageAnalysis: (requestId: string) => command<void>("cancel_image_analysis", { requestId }),
  installCoverArt: () => command<void>("install_cover_art"),
  generateCoverArt: (id: string) => command<void>("generate_song_cover", { id }),
  missingCoverCount: () => command<number>("missing_cover_count"),
  generateMissingCovers: (report: (progress: CoverBatchProgress) => void) =>
    command<CoverBatchProgress>("generate_missing_covers", { progress: new Channel(report) }),
  cancelMissingCovers: () => command<void>("cancel_missing_covers"),
  cancelCoverArt: (id: string) => command<void>("cancel_song_cover", { id }),
  selectModels: (selection: ModelSelection) => command<ModelSelection>("select_models", { selection }),
  removeModel: (target: import("./types").ModelTarget) => command<void>("remove_model", { target }),
  verifyInstalledModel: (target: import("./types").ModelTarget) => command<void>("verify_installed_model", { target }),
  listLoraSuggestions: (selection: ModelSelection) => command<LoraSuggestions>("list_lora_suggestions", { selection }),
  searchLoras: (query: string, selection: ModelSelection) => command<LoraSearchResult[]>("search_loras", { query, selection }),
  installLora: (selection: ModelSelection, source: LoraSource) => command<void>("install_lora", { selection, source }),
  installCuratedLora: (selection: ModelSelection, catalogId: string, entryId: string) =>
    command<void>("install_curated_lora", { selection, catalogId, entryId }),
  /** Gives the copy the app has made, or null if the dialog was closed. */
  importLora: (title: string, folder: boolean) => command<LoraAdapter | null>("import_lora", { title, folder }),
  removeLora: (id: string) => command<void>("remove_lora", { id }),
  useModels: (selection: ModelSelection) => command<ModelSelection>("use_models", { selection }),
  verifyImportedModels: (selection: ModelSelection) => command<void>("verify_imported_models", { selection }),
  cancelModelDownload: () => command<void>("cancel_model_download"),
  cancelTransfer: (scope: string, key?: string) => command<void>("cancel_model_download", { scope, key }),
  cancelProfileTransfer: (scope: string, selection: ModelSelection) =>
    command<void>("cancel_model_download", { scope, selection }),
  previewImport: (request: ImportRequest) => command<ImportPreview>("preview_import", { request }),
  previewMove: (songs_dir: string) => command<ImportPreview>("preview_library_move", { songsDir: songs_dir }),
  importLibrary: (request: ImportRequest) => command<ImportResult>("import_library", { request }),
  songs: async (filter: Filter = {}) => (await command<Song[]>("list_songs", { filter })).map(songUrls),
  songPage: async (filter: Filter, offset: number, limit: number) => {
    const page = await command<import("./types").SongPage>("list_song_page", { filter, offset, limit });
    return { ...page, songs: page.songs.map(songUrls) };
  },
  song: async (id: string) => songUrls(await command<Song>("get_song", { id })),
  songAudio: async (id: string, master = false): Promise<ArrayBuffer> => {
    // Tauri's postMessage fallback returns a byte array instead of an ArrayBuffer.
    const bytes = await command<ArrayBuffer | number[]>("read_song_audio", { id, master });
    return Array.isArray(bytes) ? new Uint8Array(bytes).buffer : bytes;
  },
  startMaster: (id: string, options: MasterOptions, effect?: MasterEffect) => command<void>("master_song", { id, options, effect }),
  /** The proposal per separated track, null while the song has no separated tracks. */
  proposeMaster: (id: string, { preset, style, curve, style_amount }: MasterOptions) =>
    command<MasterTreatment | null>("propose_master", { id, preset, style: style ?? null, curve: curve ?? null, styleAmount: style_amount ?? null }),
  /** Whether the song can be mastered with separated tracks without a separation model. */
  hasMasterTracks: (id: string) => command<boolean>("has_master_tracks", { id }),
  /** The style the app detects from the style, prompt and caption of the song. */
  masterStyle: (id: string) => command<MasterStyle>("master_style", { id }),
  masterCurves: () => command<MasterCurve[]>("master_curves"),
  /** Open the file dialog of the system. Chosen files get a key and their file name, never a path. */
  pickMasterCurveFiles: (title: string) => command<CurveFile[]>("pick_master_curve_files", { title, filter: "Audio" }),
  /** Measure library songs and chosen files and store the mean of their curves. */
  createMasterCurve: (name: string, songs: string[], files: string[], request: number, onProgress: (progress: CurveProgress) => void) =>
    command<MasterCurve>("create_master_curve", { name, songs, files, request, progress: new Channel(onProgress) }),
  cancelMasterCurve: (request: number) => command<void>("cancel_master_curve", { request }),
  releaseMasterCurveFiles: (files: string[]) => command<void>("release_master_curve_files", { files }),
  renameMasterCurve: (id: string, name: string) => command<void>("rename_master_curve", { id, name }),
  deleteMasterCurve: (id: string) => command<void>("delete_master_curve", { id }),
  /** Binary A/B preview with paired stereo frames and separated input peaks. */
  previewMaster: async (id: string, options: MasterOptions, request: number, effect?: MasterEffect): Promise<ArrayBuffer> => {
    const bytes = await command<ArrayBuffer | number[]>("preview_master", { id, options, effect, request });
    return Array.isArray(bytes) ? new Uint8Array(bytes).buffer : bytes;
  },
  /** Stop preparing preview `request`; a newer preview stays untouched. */
  cancelMasterPreview: (request: number) => command<void>("cancel_master_preview", { request }),
  openMasterMonitor: (id: string, request: number, tracks: boolean) =>
    command<Recordings>("open_master_monitor", { id, request, tracks }),
  masterMonitorPlan: (request: number, options: MasterOptions) =>
    command<MasterPlan>("master_monitor_plan", { request, options }),
  masterMonitorTrack: async (request: number, track: MasterTrack) => {
    const bytes = await command<ArrayBuffer | number[]>("master_monitor_track", { request, track });
    return Array.isArray(bytes) ? new Uint8Array(bytes).buffer : bytes;
  },
  closeMasterMonitor: (request: number) => command<void>("close_master_monitor", { request }),
  cancelMaster: (id: string) => command<boolean>("cancel_master", { id }),
  removeMaster: async (id: string, master: string) => songUrls(await command<Song>("remove_master", { id, master })),
  /** Choose the version for playback and export. */
  selectMaster: async (id: string, master: boolean) => songUrls(await command<Song>("select_master", { id, master })),
  generate: (request: Generation) => command<{ ids: string[] }>("generate", { request }),
  patch: (id: string, patch: { title?: string; favorite?: boolean; folder_id?: string | null }) => command<Song>("patch_song", { id, patch }),
  cancel: (id: string) => command<boolean>("cancel_song", { id }),
  /** Move a song to the trash. */
  remove: (id: string) => moveSong(id, "trash"),
  trash: async () => (await command<TrashedSong[]>("list_trash")).map(song => ({
    ...song, ...(song.has_cover && { cover_thumbnail_url: convertFileSrc(song.id, "cover-thumb") }),
  })),
  restore: (id: string) => moveSong(id, "restore"),
  /** Permanently delete songs that are in the trash. */
  purge: (ids: string[]) => command<void>("purge_songs", { ids }),
  retry: (id: string) => command<Song>("retry_song", { id }),
  folders: () => command<{ folders: Folder[]; all: number; none: number }>("list_folders"),
  saveFolder: (name: string, id: string | null = null) => command<Folder>("save_folder", { id, name }),
  deleteFolder: (id: string) => command<void>("delete_folder", { id }),
  queue: () => command<Queue>("queue"),
  workQueue: () => command<import("./types").WorkQueue>("work_queue"),
  completedWork: (offset: number) => command<import("./types").CompletedWorkPage>("completed_work", { offset }),
  cancelDownload: (id: string) => command<void>("cancel_download", { id }),
  settings: () => command<Settings>("get_settings"),
  configureAppMenu: (labels: Record<string, string>, enabled: string[]) => command<void>("configure_app_menu", { labels, enabled }),
  saveSettings: (values: SettingsPatch) => command<Settings>("save_settings", { values }),
  previewModelsFolder: (modelsDir: string) => command<FolderMovePreview>("preview_models_folder", { modelsDir }),
  moveModels: (modelsDir: string) => command<Settings>("change_models_folder", { request: { models_dir: modelsDir } }),
  /** An empty folder stands for the data folder of the app. */
  previewMediaFolder: (mediaDir: string) => command<FolderMovePreview>("preview_media_folder", { mediaDir }),
  moveMedia: (mediaDir: string) => command<Settings>("change_media_folder", { request: { media_dir: mediaDir } }),
  openSongsFolder: () => command<void>("open_songs_folder"),
  phoneAccess: () => command<import("./types").PhoneAccess>("phone_access_status"),
  setPhoneAccess: (change: { enabled?: boolean; newToken?: boolean }) => command<import("./types").PhoneAccess>("set_phone_access", { enabled: change.enabled ?? null, newToken: change.newToken ?? false }),
  generationPolicy: (selection?: ModelSelection, refresh = false) => command<GenerationPolicy>("generation_policy", { selection: selection ?? null, refresh }),
  songTextBudget: (request: Generation) => command<import("./react/generation/text-budget").SongTextBudget>("song_text_budget", { request }),
  generationFormPreferences: () => command<GenerationFormPreferences>("get_generation_form_preferences"),
  saveGenerationFormPreferences: (values: GenerationFormPreferences) => command<void>("save_generation_form_preferences", { values }),
  health: () => command<Health>("health"),
  analyze: async (file: File, selection?: ModelSelection) => {
    if (file.size > 60 * 1024 * 1024) throw new Error("audio_size");
    const query = new URLSearchParams({ filename: analysisFilename(file.name) });
    if (selection) query.set("selection", JSON.stringify(selection));
    return uploadAudio<Record<string, unknown>>("analyze", file, query);
  },
  export: (request: ExportRequest) => command<boolean>("export_file", { request }),
  checkUpdate: (stream: UpdateStream | null = null) => command<Update>("check_update", { stream }),
  exit: () => command<void>("exit_app"),
};
