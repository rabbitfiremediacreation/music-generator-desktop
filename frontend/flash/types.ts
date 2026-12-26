import type { DownloadProgress } from "../types";

/** With `extend`, the new version goes past the old end, up to the duration of the request. */
export interface FlashRetake { song_id: string; seconds: number; extend?: boolean }
/** The parts the language model writes one after another: song plan, ABC score and music. */
export type FlashStage = "plan" | "abc" | "music";
export interface FlashStageSampling { temperature?: number; top_k?: number; top_p?: number; penalty?: number; window?: number }
export type FlashSampling = Partial<Record<FlashStage, FlashStageSampling>>;
export type FlashSampler = "midpoint" | "euler" | "ab3";
/** Mirrors `FlashOptions` in `src-tauri/src/flash/options.rs`. */
export interface FlashOptions {
  auto_duration?: boolean;
  compose?: boolean;
  score?: string;
  score_semitones?: number;
  /** Moves only the vocal line, from -2 to 2 octaves. Needs a score. */
  score_octaves?: number;
  bpm?: number;
  keyscale?: string;
  timesignature?: string;
  language?: string;
  /** Replaces the description in the song plan, up to 2,048 characters. */
  plan_caption?: string;
  /** Score and music then follow only `plan_caption`. */
  plan_caption_prompt?: boolean;
  /** Only values that differ from the model's own. */
  sampling?: FlashSampling;
  /** Without one the song is rendered with `midpoint`. */
  sampler?: FlashSampler;
  /** Overlap of two pieces in frames, 25 per second. Without one it is 16. */
  redo?: 12 | 16 | 32;
  /** `false` renders the whole song at once after its last note is written. */
  streaming?: boolean;
  retake?: FlashRetake;
  /** The song whose score this version follows. It may have been deleted since. */
  source_song_id?: string;
}
/** What every field for a single Flash setting gets. */
export interface FlashSettingProps { options: FlashOptions; update: (patch: FlashOptions) => void }
export interface FlashConsent {
  license: string; license_sha256: string; policy_revision: string; model_revision: string; accepted_at: string;
}
export interface FlashTerms {
  license: string; text: string; sha256: string; policy_revision: string; model_revision: string;
  source_url: string; accepted: boolean; record: FlashConsent | null;
}
export interface FlashComponent { name: string; version: string; source: string; license: string; bytes: number | null }
export interface FlashStatus {
  installed: boolean; update_available: boolean; installing: boolean; running: boolean;
  unsupported_reason: string | null;
  components: FlashComponent[];
  runtime_bytes: number; sessions_bytes: number; free_bytes: number | null; folders: string[];
}
/** Ways to continue a song that its engine and its intermediate results still allow. */
export interface FlashContinuation { retake: boolean; extend: boolean }
export interface FlashLiveStatus {
  song_id: string;
  status: "created" | "queued" | "running" | "pausing" | "paused" | "stopped" | "complete" | "failed" | "unknown";
  frames: number; sample_rate: number; score: string | null; keep: boolean;
}
export type FlashControl = "pause" | "resume" | "stop_and_keep";
export type FlashInstallProgress = DownloadProgress | null;

/** A part of a finished song in seconds, calculated from its score. */
export interface FlashSection { name: string; start: number; end: number }
/** A section as the score writes it. Its index names it when the score is rearranged. */
export interface FlashScorePart { name: string; seconds: number }
/** Chord positions count in bars from the start of their section. Music before the first named section has an empty name. */
export interface FlashSheetSection { name: string; bars: number; chords: { name: string; bar: number }[] }
/** The vocal line as ABC with an eighth note as unit. Music before the first named section has an empty name. */
export interface FlashLeadSheet { key: string; tempo: number; metre: string; clef: string; sections: { name: string; lines: string[] }[] }
export interface FlashChordSheet { key: string; tempo: number; metre: string; sections: FlashSheetSection[] }
