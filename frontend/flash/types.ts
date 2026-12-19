import type { DownloadProgress } from "../types";

/** With `extend`, the new version goes past the old end, up to the duration of the request. */
export interface FlashRetake { song_id: string; seconds: number; extend?: boolean }
/** Mirrors `FlashOptions` in `src-tauri/src/flash/options.rs`. */
export interface FlashOptions {
  auto_duration?: boolean;
  compose?: boolean;
  score?: string;
  score_semitones?: number;
  bpm?: number;
  keyscale?: string;
  timesignature?: string;
  language?: string;
  retake?: FlashRetake;
  /** The song whose score this version follows. It may have been deleted since. */
  source_song_id?: string;
}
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
  runtime_bytes: number; sessions_bytes: number; free_bytes: number | null; folder: string;
}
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
