/** Datasets for training adapters, as `src-tauri/src/training` sends them. */
export type UsageRight = "own" | "permission" | "public_domain";
export type Split = "train" | "held_out";
export type Issue = "no_training_clip" | "usage_right" | "caption" | "too_short" | "too_long";

export interface DatasetSummary { id: string; name: string; recordings: number; seconds: number; ready: boolean }

/** A section of a recording, in seconds from its beginning. */
export interface Clip { id: string; start: number; end: number; caption: string; lyrics: string; issues: Issue[] }

/** An empty language or key and a tempo of 0 mean that it is unknown. */
export interface Recording {
  id: string; name: string; seconds: number; usage_right: UsageRight | null; split: Split;
  language: string; bpm: number; key: string;
  /** The only provider whose models may train with this recording, if a license limits it. */
  trains_only: string | null;
  clips: Clip[]; issues: Issue[];
}

export interface Dataset { id: string; name: string; trigger_word: string; recordings: Recording[]; issues: Issue[]; ready: boolean }
export interface RecordingAudio { url: string; peaks: number[] }

export type DatasetChange = Partial<Pick<Dataset, "name" | "trigger_word">>;
export type RecordingChange = Partial<Pick<Recording, "name" | "split" | "language" | "bpm" | "key"> & { usage_right: UsageRight }>;
export type ClipChange = Partial<Pick<Clip, "start" | "end" | "caption" | "lyrics">>;

/** The longest file the app imports. The backend checks it again. */
export const MAX_FILE_BYTES = 250 * 1024 ** 2;
