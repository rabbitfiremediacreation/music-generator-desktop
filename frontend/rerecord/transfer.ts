import { MAX_SCORE_BYTES } from "../flash/options";
import { FLASH_PROVIDER, flashResult, isFlashSong } from "../flash/profile";
import { providerName } from "../song-model";
import { songDuration } from "../song-result";
import type { Generation, ModelSelection, Song } from "../types";
import { YUE2_MAX_SCORE_BYTES } from "../yue2/inventory";

export const YUE2_PROVIDER = "yue2";

/** What the other model accepts. The backend checks the same limits when the song is queued. */
interface Target { provider: string; name: string; maxScoreBytes: number; maxSeconds: number }
const target = (provider: string, maxScoreBytes: number, maxSeconds: number): Target =>
  ({ provider, name: providerName(provider) ?? provider, maxScoreBytes, maxSeconds });
const YUE2 = target(YUE2_PROVIDER, YUE2_MAX_SCORE_BYTES, 360);
const FLASH = target(FLASH_PROVIDER, MAX_SCORE_BYTES, 600);

/** A finished song's score with everything the other model needs to record it again. */
export interface Transfer { song: Song; score: string; bytes: number; seconds: number; target: Target }

const isYue2Song = (song: Song) => (song.params.model_selection?.provider ?? song.engine) === YUE2_PROVIDER;

/** The score of a YuE2 song: the one the model planned itself, or the one it was given. */
function yue2Score({ result_meta: meta }: Song): unknown {
  return meta?.planned_score || meta?.abc;
}

/** The stored score of the whole song. Songs rendered in several parts only keep the score of the first one. */
function storedScore(song: Song): string | undefined {
  if (Number(song.result_meta?.extended_duration_parts) > 1) return undefined;
  const score = isFlashSong(song) ? flashResult(song)?.score : isYue2Song(song) ? yue2Score(song) : undefined;
  return typeof score === "string" && score.trim() ? score : undefined;
}

/** The score, its target and the length of the recording, or nothing if this song has no score to pass on. */
export function scoreTransfer(song: Song): Transfer | undefined {
  const score = song.status === "done" ? storedScore(song) : undefined;
  if (!score) return undefined;
  const planned = isFlashSong(song) ? flashResult(song)?.plan?.duration : undefined;
  return {
    song, score, bytes: new TextEncoder().encode(score).length,
    seconds: Math.ceil(planned ?? songDuration(song) ?? song.params.duration ?? 0),
    target: isFlashSong(song) ? YUE2 : FLASH,
  };
}

export type TransferProblem = "score_too_large" | "song_too_long";

/** Why the other model cannot take over this score. Nothing is shortened to make it fit. */
export function transferProblem({ bytes, seconds, target }: Transfer): TransferProblem | undefined {
  if (bytes > target.maxScoreBytes) return "score_too_large";
  if (seconds > target.maxSeconds) return "song_too_long";
}

/**
 * The form contents for the recording by the other model, linked to the original.
 * Settings of the first model mean nothing to the second one, so only the music itself is passed on.
 */
export function rerecording({ song, score, seconds, target }: Transfer, selection: ModelSelection): Song {
  const { style, prompt, lyrics, instrumental } = song.params;
  const params: Generation = {
    model_selection: selection, prompt: "", style: [style, prompt].filter(text => text?.trim()).join(", ") || song.caption,
    lyrics: lyrics || song.lyrics || "", instrumental: instrumental || song.lyrics === "[Instrumental]",
    duration: seconds || undefined, seed: -1, variants: 1,
  };
  if (target.provider === YUE2_PROVIDER) params.yue2 = { abc: score, cot: "full", source_song_id: song.id };
  else params.flash = { score, source_song_id: song.id };
  return { ...song, title: song.title && `${song.title} (${target.name})`, engine: target.provider, params, result_meta: null };
}
