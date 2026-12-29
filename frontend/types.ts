import type { SongMaster } from "./mastering/types";
import type { AudioFormat } from "./audio-formats";
import type { TextRun } from "./flash/chord-sheet/lines";
import type { FlashOptions, FlashSampler } from "./flash/types";

export type UpdateStream = "stable" | "daily" | "develop";
export type CpuIterationBehavior = "ask" | "limit_30" | "continue";
export type StemEngine = "pytorch" | "audio_cpp";
export interface McpSettings { enabled: boolean; port: number; scope: "local" | "network" }
export interface McpHttpConnection { url: string; token: string; client_config: string }
export interface McpSettingsStatus extends McpSettings {
  running: boolean; url: string | null; urls: string[]; config_path: string; client_config: string;
  managed_by_environment: boolean; error: string | null; certificate_fingerprint?: string | null;
}
export interface Settings {
  models_dir: string; songs_dir: string; media_dir: string; lm_model: string; dit: "standard" | "xl";
  model_provider: string; synthesis_model: string;
  model_profiles?: Record<string, ModelSelection>;
  lm_device: "auto" | "cpu"; export_format: AudioFormat; mp3_available?: boolean;
  export_formats?: AudioFormat[];
  expert_mode: boolean;
  generate_cover_art?: boolean;
  labs_new_lyrics?: boolean;
  labs_voices?: boolean;
  labs_older_gpus?: boolean;
  labs_flash_vulkan?: boolean;
  labs_acemusic_cpp?: boolean;
  labs_training?: boolean;
  labs_vst3?: boolean;
  labs_debug_tools?: boolean;
  labs_sound_effects?: boolean;
  labs_rerecord?: boolean;
  labs_chord_sheet?: boolean;
  labs_lead_sheet?: boolean;
  cover_art_supported?: boolean;
  cover_art_installed?: boolean;
  update_stream: UpdateStream;
  cpu_iteration_behavior: CpuIterationBehavior;
  stem_engine?: StemEngine;
  flash_dit_precision?: string;
  flash_low_vram?: boolean;
  recommended_profiles?: ModelSelection[];
  starter_profiles?: ModelSelection[];
  poll_interval: number; timeout_minutes: number; mode: "single" | "split";
  vae_chunk: number | null; tested_fingerprint: string; setup_complete: boolean;
  songs_dir_default?: string; models_dir_default?: string; media_dir_default?: string; dit_xl_available?: boolean;
}
export interface GenerationFormPreferences {
  duration: number; bpm: number; inference_steps: number; lm_temperature: number; variants: number;
}
export type RemixMode = "cover" | "cover-nofsq" | "repaint" | "extend" | "extract" | "complete";
export type OpenRemix = (song: Song, mode?: "extend") => void;
/** The form field the user most likely wants to change after a song was taken over. */
export type ReuseFocus = "style" | "lyrics";
export type ReuseSong = (song: Song, focus?: ReuseFocus) => void;
export interface SongExtension {
  seconds: number;
  transition: "auto" | "manual" | "end";
  cut_seconds?: number;
  crossfade_ms?: number;
}
/** Model and recorded terms of the source recording, if it was not made with ACE-Step. Only the backend sets it. */
export interface RemixOrigin { engine?: string; model_selection?: ModelSelection; output_usage?: unknown; score?: RemixOrigin }
export interface ModelInferenceOptions {
  ace?: import("./ace-parameters").AceOptions;
  heartmula?: import("./heartmula-3b").HeartMuLa3BRequested;
  stable_audio?: { apg_scale?: number; sampler_mode?: "pingpong" | "euler"; negative_prompt?: string };
  mimetic?: { negative_prompt?: string };
  minimax?: import("./minimax-music3").MiniMaxOptions;
  magenta?: import("./magenta/options").MagentaOptions;
  musicgen?: { use_sampling?: boolean; temperature?: number; top_k?: number; top_p?: number; cfg_coef?: number; two_step_cfg?: boolean };
  magnet?: import("./magnet-small").MagnetOptions;
  mulacover?: import("./mulacover-options").MulacoverRequested;
  text2midi?: import("./text2midi").Text2midiOptions;
  acemusic_cpp?: { low_vram: boolean };
}
export interface Generation extends ModelInferenceOptions {
  model_selection?: ModelSelection;
  lora?: LoraUse;
  yue2_nar_lora?: LoraUse;
  reference_audio?: string;
  remix?: { mode: RemixMode; source_song_id?: string; extension?: SongExtension; origin?: RemixOrigin | null };
  prompt?: string; style?: string; caption?: string; lyrics?: string; instrumental?: boolean;
  keep_caption?: boolean; title?: string; duration?: number; bpm?: number; bars?: number; keyscale?: string;
  ignore_recommended_duration?: boolean;
  timesignature?: string; vocal_language?: string; seed?: number; variants?: number;
  inference_steps?: number; cfg_scale?: number; lm_temperature?: number; group_id?: string; folder_id?: string | null;
  yue2?: Yue2Options;
  flash?: FlashOptions;
}
export type Yue2Sampling = Partial<Record<"temperature" | "top_p" | "top_k" | "repetition_penalty" | "penalty_window" | "min_tokens" | "max_tokens", number>>;
export interface Yue2Options {
  lm_seed?: number;
  steps?: number;
  cot?: "full" | "melody" | "off";
  cfg_scale?: number;
  peak_clip?: number;
  abc?: string;
  /** The song whose score this recording follows. */
  source_song_id?: string;
  abc_sampling?: Yue2Sampling;
  semantic_sampling?: Yue2Sampling;
}
export type OutputKind = "audio" | "midi";
/** A song rendered with a number of steps. The active one is named by the song's file and `inference_steps`. */
export interface Rendition { id: string; steps: number; status: Song["status"]; error?: string | null; sampler?: FlashSampler }
export interface Song {
  master?: SongMaster | null;
  master_active?: boolean;
  renditions?: Rendition[];
  stem_project_count?: number;
  stem_mix_count?: number;
  stem_status?: "queued" | "running" | "done" | "error" | "cancelled";
  id: string; group_id: string; created_at: string; finished_at: string | null;
  started_at?: string | null;
  status: "queued" | "running" | "done" | "error" | "cancelled"; message: string | null;
  title: string | null; caption: string; lyrics: string | null; seed: number;
  params: Generation & { model_input?: string; lora_adapter?: LoraAdapter; score_origin?: RemixOrigin; generation_profile?: { provider?: string; model_revision?: string; capabilities?: Partial<ModelAbilities> } };
  result_meta: Record<string, unknown> | null; file: string | null;
  engine?: string | null;
  output_kind?: OutputKind; audio_missing: boolean;
  favorite: boolean; folder_id: string | null; letter: string; path: string | null; url?: string | null;
  cover_path?: string; cover_url?: string; cover_thumbnail_url?: string;
}
/** A deleted song that can still be restored. */
export interface TrashedSong extends Pick<Song, "id" | "title" | "caption" | "created_at"> {
  deleted_at: string; has_cover: boolean; cover_thumbnail_url?: string;
}
export interface Folder { id: string; name: string; count: number }
export interface Filter { q?: string; favorites?: boolean; group?: string; folder?: string; recorded?: boolean }
export interface SongPage { songs: Song[]; total: number }
export interface CoverBatchProgress {
  total: number; processed: number; failed: number; last_failure: [string, string] | null;
}
export interface Queue { progress: JobProgress | null; running: { id: string; caption: string; message: string | null; kind: WorkJob["kind"] }[]; queued: number; active: boolean; library: { count: number; bytes: number }; audio_export?: { default_format: AudioFormat; formats: AudioFormat[] } }

export interface WorkJob {
  id: string; caption: string; title?: string | null; status: "queued" | "running"; kind: "song" | "separation" | "export" | "stem_generation" | "quality" | "master" | "training" | "comparison";
  progress?: number | null;
}
export interface QueuedDownload {
  id: string; file: string; phase: "queued" | "downloading" | "verifying" | "done" | "cancelled" | "error";
  downloaded: number; total: number; error: string | null;
}
export interface WorkQueue {
  jobs: WorkJob[]; progress: Pick<JobProgress, "job_id" | "phase" | "step" | "overall_percent"> | null; downloads: QueuedDownload[]; download_limit: number;
}
export interface CompletedWorkPage {
  jobs: { id: string; kind: WorkJob["kind"] | "remix"; label: string | null; finished_at: string; status: "done" | "error" | "cancelled" }[];
  next_offset: number | null;
}
export type BackendReason = "cpu_requested" | "lm_selftest_failed" | "cuda_architecture_unsupported" | "cuda_initialization_failed";
export interface ComponentBackend {
  state: "not_started" | "unconfirmed" | "confirmed" | "stopped";
  backend: "cuda" | "vulkan" | "metal" | "cpu" | "unknown";
  device: string | null; reason: BackendReason | null;
}
export interface BackendStatus {
  state: "not_started" | "running" | "stopped";
  synthesis: ComponentBackend; language_model: ComponentBackend;
}
export interface Health { ok: boolean; error?: string; props?: { models?: Record<string, string[]> }; backend_status: BackendStatus }
export interface SetupResult { ok: boolean; mode: string; backend_status: BackendStatus }
export interface EngineVersion { tag: string | null; revision: string }
export interface EnginePackage {
  id: string; bytes: number; installed: boolean; update_available: boolean; removable: boolean; install_command: string | null;
  installed_version: EngineVersion | null; available_version: EngineVersion | null;
}
export interface CudaStatus {
  state: "not_applicable" | "unsupported_build" | "unsupported_gpu" | "check_failed" | "driver_missing" | "driver_error" | "runtime_missing" | "cuda_failed" | "ready";
  download_bytes: number; details: string | null;
}
export interface InstalledBuild { version: string; stream: UpdateStream }
export interface Update { native?: boolean; available: boolean; return_to_stable?: boolean; current: string; latest?: string; url?: string | null; notes?: string | null }
export interface Model { file: string; estimated_bytes: number; sha256: string; kind: string }
export interface Bootstrap {
  recommended_profiles: ModelSelection[];
  starter_profiles?: ModelSelection[];
  optional_engines?: boolean;
  needs_setup: boolean; settings: Settings; version: string; data_dir: string; error: string | null;
  installed_build: InstalledBuild;
  hardware: {
    ram_bytes: number; gpu: string; vram_bytes: number | null; recommended_lm: string; vae_chunk: number | null; platform: string; integrated_gpu?: boolean;
    /** An NVIDIA card is installed, even without a driver. `nvidia` describes a usable one. */
    nvidia_card?: boolean;
    nvidia?: { compute_capability: string | null; driver_version: string | null } | null;
    cuda?: { minimum_compute_capability: string; architecture_supported: boolean | null } | null;
  };
  title_model: Model;
  manifest: { version: number; base_url: string; models: Model[] };
}
export interface SetupRequest { lm: string; xl: boolean; models_dir: string; songs_dir: string }
/** `file` names the current file. With several `files` it is only one of them. */
export interface DownloadProgress { file: string; files: number; phase: "downloading" | "verifying" | "installing"; downloaded: number; total: number; bytes_per_second: number }

export type SongPhase = "starting" | "loading" | "generation" | "planning" | "lm" | "synth" | "dit" | "vae" | "converting" | "saving" | "saving_midi" | "title" | "title_download" | "cover_art" | "complete";
export type TrainingPhase = "training_prepare" | "training_cache" | "training_train";
export interface JobProgress {
  job_id: string; sequence: number; phase: SongPhase | TrainingPhase;
  step: number | null; total_steps: number | null; elapsed_seconds: number;
  overall_percent?: number;
  estimated_remaining_seconds?: number;
}

export interface ModelSelection { provider: string; synthesis: string; language: string }
export interface HuggingFacePin {
  source: { repository: string; revision: string; path: string };
  bytes: number;
  sha256: string;
}
export interface HuggingFaceCandidate {
  pin: HuggingFacePin;
  provider: string;
  role: string;
  family: string;
  precision: string;
  estimated_ram_bytes?: number | null;
  selection: ModelSelection | null;
}
export interface HuggingFaceDiscovery {
  candidates: HuggingFaceCandidate[];
  unavailable_repositories: string[];
}
/** One row of the installed models, as the backend addresses it. */
export type ModelTarget = { kind: "file"; file: string } | { kind: "profile"; selection: ModelSelection } | { kind: "vision" };
export interface ModelAbilities {
  min_duration: number; max_duration: number; max_variants: number;
  prompt: boolean; lyrics: boolean; lyrics_required: boolean; instrumental: boolean;
  instrumental_experimental?: boolean;
  style_description?: boolean;
  bpm: boolean; advanced: boolean; analysis: boolean;
  reference_audio?: boolean;
  yue2_options?: boolean;
  flash_options?: boolean;
  /** Retakes, score transposition and the live preview need the publisher's own service. */
  flash_service?: boolean;
  /** Set while the Labs switch widens the sound effects model. */
  sound_effects?: boolean;
  max_seed?: number;
  bars?: number[];
  output_kind?: OutputKind;
  inference?: InferenceControls;
}
export interface InferenceRange {
  min: number; max: number; default: number; step?: number;
}
export interface InferenceControls {
  steps?: InferenceRange;
  cfg_scale?: InferenceRange;
}
export interface ProfileSource {
  id: string; role: string; repository: string; revision: string; license: string; license_url: string;
  source_url?: string;
  gated?: boolean;
}
export interface ProfilePlatform {
  os: string; arch: string; backend: string; minimum_ram_bytes: number; minimum_vram_bytes?: number | null;
}
interface ProfileRuntimeComponent { name: string; revision: string; source: string; license: string; license_url: string }
export interface CatalogProfile {
  selection: ModelSelection; name: string; files: string[]; capabilities: ModelAbilities;
  estimated_ram_bytes: number;
  acquisition?: "download" | "manual";
  upstream_sources: ProfileSource[];
  /** What the user can choose for this engine in the settings. Missing if it offers nothing. */
  engine_settings?: {
    dit_precision: string[]; low_vram: boolean;
    /** Computers with less memory always run the engine with Low VRAM. */
    low_vram_below_ram_bytes: number;
  };
  /** `open_native` marks Open Native Engines (ONE), which run without Python and are preferred. */
  runtime: ProfileRuntimeComponent & { components?: ProfileRuntimeComponent[]; open_native?: boolean };
  usage: { model_use: string; redistribution: string; outputs: string; policy_url?: string; noncommercial_evaluation?: boolean };
  platforms: ProfilePlatform[];
  evaluation_platforms?: ProfilePlatform[];
  runtime_note?: string;
  expert_only?: boolean;
  experimental?: boolean;
  available: boolean; engine_installed?: boolean; engine_update_available?: boolean; unavailable_reason?: string | null;
  /** The downloadable package with this engine. Missing if the app offers none. */
  engine_package?: string | null;
  /** Set when only RAM blocks an otherwise supported platform target. */
  unavailable_ram?: { required_bytes: number; available_bytes: number } | null;
  /** Set when a supported platform target lacks VRAM; `available_bytes` is null when it is unknown. */
  unavailable_vram?: { required_bytes: number; available_bytes: number | null } | null;
  install_command?: string;
}
export interface ActiveGenerationProfile {
  selection: ModelSelection; name: string; capabilities: ModelAbilities;
  analysis_available?: boolean;
  available: boolean; unavailable_reason?: string | null;
}
export interface CatalogModel {
  file: string; provider: string; role: "synthesis" | "language" | "dependency" | "weights" | "codec" | "tokenizer" | "config" | "license"; family: string;
  category?: "llm" | "embedding";
  precision: string; estimated_bytes: number; sha256: string; recommended_steps: number | null; suggested_steps?: number | null;
  verified: boolean; present: boolean; partial_bytes: number;
  source?: { repository: string; revision: string; path: string } | null;
  hf_discovered?: boolean;
}
export interface TitleModel extends Model { verified: boolean; present: boolean; partial_bytes: number }
export interface VisionModel {
  files: Model[]; enabled: boolean; runtime_available: boolean; verified: boolean; present: boolean;
  estimated_bytes: number; download_bytes: number; local_bytes: number;
}
export interface MusicSuggestion {
  prompt: string; style: string; bpm: number; timesignature: "2" | "3" | "4" | "6";
}
export interface LoraUse { id: string; scale: number }
export interface LoraSource { repository: string; revision: string; directory: string; weights?: string; local?: boolean }
/** Where an adapter of the user's own training comes from. */
export interface TrainedLora { trainer: string; step: number; rank: number; alpha: number; trigger?: string | null }
export interface LoraAdapter {
  id: string; source: LoraSource; license: string | null; base: string | null;
  base_revision: string | null; bytes: number; verified?: boolean;
  yue_stage?: "ar" | "nar" | "ar_nar";
  minimax_stage?: "lm" | "dit";
  trained?: TrainedLora | null;
}
export interface LoraSearchResult {
  adapter: LoraAdapter;
  compatibility: "compatible" | "different_base" | "unknown" | "unavailable";
}
interface LoraLicense {
  identifier: string | null;
  evidence_url: string | null;
}
export interface LoraRuntimeEvidence {
  status: "not_run" | "community_reported" | "reproduced";
  evidence_url: string | null;
  reported_at: string | null;
  app_build: string | null;
  os: string | null;
  adapter_revision_reported: string | null;
  base_revision_reported: string | null;
  base_synthesis_file_reported: string | null;
  engine_revision_reported: string | null;
  performed_by_this_audit: boolean;
}
export interface LoraSuggestion {
  entry_id: string;
  app_adapter_id: string;
  name: string;
  source: LoraSource;
  source_url: string;
  family: string;
  download_bytes: number;
  license: LoraLicense;
  base_licenses: (LoraLicense & { repository: string })[];
  training_base_revision: string | null;
  canonical_base_repository: string | null;
  canonical_base_subdirectory: string;
  observed_base_revision: string | null;
  app_expected_base_revision: string | null;
  runtime_revisions: { repository: string; revision: string }[];
  reviewed_at: string;
  evidence_urls: string[];
  runtime: LoraRuntimeEvidence;
  full_weights_sha256_verified: boolean;
  status: "curated" | "candidate" | "held" | "research_only";
  show_by_default: boolean;
  installable: boolean;
  suggested_scale: number | null;
  native_dcw_mapping: { "ace.dcw_scaler": number; "ace.dcw_high_scaler": number } | null;
  notes_de: string;
}
export interface LoraSuggestions {
  catalog_id: string;
  family: string | null;
  profile_available: boolean;
  suggestions: LoraSuggestion[];
}
export interface ModelCatalog {
  title_model: TitleModel;
  vision_model?: VisionModel;
  loras?: LoraAdapter[];
  version: number; revision: string; models: CatalogModel[];
  expert_mode: boolean; expert_families: string[];
  basic_models: { synthesis: string[]; language: string[] };
  recommended_profiles: ModelSelection[];
  starter_profiles?: ModelSelection[];
  profiles?: CatalogProfile[];
  providers: { id: string; name: string; status: "available" | "planned" | "preview"; adapter: string | null; source: string }[];
  ace_step_available?: boolean;
  /** The downloadable package with the ACE-Step engine. Missing if the app offers none. */
  ace_step_package?: string | null;
  ace_step_update_available?: boolean;
  selection: ModelSelection; hardware: Bootstrap["hardware"]; free_bytes: number | null;
  model_profiles?: Record<string, ModelSelection>;
  models_dir: string; busy: boolean;
}

/** The requested song length; null when the model chose it. */
export interface ModelRunLength { duration_seconds: number | null }
/** Local evidence for one model: the longest finished song and the shortest open memory failure. */
export interface ModelRunSummary { selection: ModelSelection; completed: ModelRunLength | null; out_of_memory: ModelRunLength | null }

export type SettingsPatch = Partial<Pick<Settings, "timeout_minutes" | "songs_dir" | "models_dir" | "lm_device" | "export_format" | "expert_mode" | "cpu_iteration_behavior" | "update_stream" | "generate_cover_art" | "labs_new_lyrics" | "labs_voices" | "labs_older_gpus" | "labs_flash_vulkan" | "labs_acemusic_cpp" | "labs_training" | "labs_vst3" | "labs_debug_tools" | "labs_sound_effects" | "labs_rerecord" | "labs_chord_sheet" | "labs_lead_sheet" | "stem_engine" | "flash_dit_precision" | "flash_low_vram">>;

/** A line of sheet music. Its shapes are outlines as SVG path data with a matrix, and its lengths count in units of its width. */
export interface Staff {
  width: number; height: number;
  shapes: { path: string; matrix: number[] }[];
  texts: { line: TextRun[]; x: number; y: number; size: number; centred: boolean }[];
}
/** A sheet broken into pages, with every line of text as parts that start at a column. */
export interface SheetPdf { title: string; notice: TextRun[]; pages: { lines: TextRun[][]; staves?: Staff[] }[] }
/** Export content and dialog labels; the destination is chosen in the backend's native dialog. */
export interface ExportRequest { kind: "audio" | "midi" | "score_midi" | "chord_sheet" | "lead_sheet" | "lyrics" | "zip"; id: string | null; folder: string | null; extension: string; title: string; format?: AudioFormat; sheet?: SheetPdf }
export interface ImportRequest { root: string; songs_source: string | null; songs_dir: string; allow_partial: boolean }
export interface MissingAudio { id: string; title: string; file: string | null }
export interface ImportIssue { code: string; path: string }
export interface ImportPreview {
  songs: number; folders: number; files: number; bytes: number; free_bytes: number | null;
  songs_source: string; missing: MissingAudio[]; issues: ImportIssue[]; can_import: boolean;
}
export interface ImportResult { songs: number; files: number; songs_dir: string; missing: MissingAudio[]; skipped_curves: number }
/** What moving the managed model files into another folder involves. */
export interface FolderMovePreview { files: number; bytes: number; existing: number; copy_required: boolean; free_bytes: number | null; can_move: boolean }
export interface ImportProgress { phase: "checking" | "copying" | "committing"; copied_bytes: number; total_bytes: number; files: number; total_files: number }

export interface GenerationPolicy {
  backend: "cpu" | "gpu" | "unknown";
  legacy_inference_steps?: number;
  probed_backend?: "cpu" | "gpu" | "unknown";
  detected_backend?: ComponentBackend["backend"];
  lm_device?: "auto" | "cpu";
  backend_status?: BackendStatus;
  cpu_iteration_behavior: CpuIterationBehavior;
  recommended_steps: number;
  defaults: GenerationFormPreferences;
  capabilities?: ModelAbilities;
  analysis_available?: boolean;
  available?: boolean;
  unavailable_reason?: string | null;
}

/** Shared access switch for the native app and the HTTPS web app. */
export interface PhoneAccess {
  enabled: boolean; port: number; token: string; addresses: string[];
  web_port?: number; web_addresses?: string[]; certificate_fingerprint?: string | null;
}
