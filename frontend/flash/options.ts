import type { Song } from "../types";
import { planCaptionProblem } from "./plan-caption";
import { flashResult } from "./profile";
import { changedSampling } from "./sampling";
import type { FlashOptions } from "./types";

export const MAX_SCORE_BYTES = 32 * 1024;

/** Mirrors the checks in `src-tauri/src/flash/options.rs`, except for text lengths, which `useTextBudget` reads from there. */
export function flashOptionsProblem({ score, bpm, plan_caption }: FlashOptions): string | undefined {
  const music = score?.trim();
  if (music && (new TextEncoder().encode(music).length > MAX_SCORE_BYTES || !/K:[^]*\|/.test(music))) return "flash_invalid_score";
  if (bpm !== undefined && !(bpm >= 1 && bpm <= 300)) return "flash_invalid_options";
  if (planCaptionProblem(plan_caption)) return "flash_invalid_plan_caption";
}

/** Send only options that have an effect, so untouched forms keep the model's own choices. */
export function flashRequest(options: FlashOptions, instrumental: boolean): FlashOptions | undefined {
  const { retake: _retake, ...request } = options;
  if (request.score?.trim()) delete request.compose;
  else delete request.score;
  if (!request.score) {
    delete request.score_semitones;
    delete request.score_octaves;
    delete request.source_song_id;
  }
  if (instrumental) delete request.language;
  if (request.streaming === false) delete request.redo;
  if (!request.auto_duration) delete request.auto_duration;
  if (!request.plan_caption?.trim()) {
    delete request.plan_caption;
    delete request.plan_caption_prompt;
  }
  request.sampling = changedSampling(request.sampling);
  const entries = Object.entries(request).filter(([, value]) => value !== undefined && value !== "");
  return entries.length ? Object.fromEntries(entries) : undefined;
}

/** A reused song starts a new piece; only the retake action continues the old recording. */
export function reusedFlashOptions(song: Pick<Song, "params" | "result_meta">, withScore = false): FlashOptions {
  const { retake: _retake, ...options } = song.params.flash ?? {};
  const score = withScore ? flashResult(song)?.score?.trim() : undefined;
  return score ? { ...options, score, score_semitones: undefined, score_octaves: undefined } : options;
}
