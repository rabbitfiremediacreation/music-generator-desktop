import type { Song } from "../types";
import { flashResult } from "./profile";
import type { FlashOptions } from "./types";

export const MAX_SCORE_BYTES = 32 * 1024;
const MAX_TEXT_CHARACTERS = 4096;

/** Mirrors the checks in `src-tauri/src/flash/options.rs`; the service validates the music itself. */
export function flashOptionsProblem({ score, bpm }: FlashOptions, ...texts: string[]): string | undefined {
  const music = score?.trim();
  if (music && (new TextEncoder().encode(music).length > MAX_SCORE_BYTES || !/K:[^]*\|/.test(music))) return "flash_invalid_score";
  if (bpm !== undefined && !(bpm >= 1 && bpm <= 300)) return "flash_invalid_options";
  if (texts.reduce((total, text) => total + [...text].length, 0) > MAX_TEXT_CHARACTERS) return "flash_text_too_long";
}

/** Send only options that have an effect, so untouched forms keep the model's own choices. */
export function flashRequest(options: FlashOptions, instrumental: boolean): FlashOptions | undefined {
  const { retake: _retake, ...request } = options;
  if (request.score?.trim()) delete request.compose;
  else delete request.score;
  if (!request.score) {
    delete request.score_semitones;
    delete request.source_song_id;
  }
  if (instrumental) delete request.language;
  if (!request.auto_duration) delete request.auto_duration;
  const entries = Object.entries(request).filter(([, value]) => value !== undefined && value !== "");
  return entries.length ? Object.fromEntries(entries) : undefined;
}

/** A reused song starts a new piece; only the retake action continues the old recording. */
export function reusedFlashOptions(song: Pick<Song, "params" | "result_meta">, withScore = false): FlashOptions {
  const { retake: _retake, ...options } = song.params.flash ?? {};
  const score = withScore ? flashResult(song)?.score?.trim() : undefined;
  return score ? { ...options, score, score_semitones: undefined } : options;
}
