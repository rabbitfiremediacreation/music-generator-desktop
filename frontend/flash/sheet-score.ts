import { providerName } from "../song-model";
import type { Song } from "../types";
import { flashResult, isFlashSong } from "./profile";

const provider = (song: Song) => song.params.model_selection?.provider ?? song.engine ?? "";

/** Name of the model that wrote the score of a song. A song can follow the score of another model. */
export function scoreModel(song: Song): string {
  const { score_origin, remix } = song.params, origin = score_origin ?? remix?.origin?.score;
  const author = origin?.model_selection?.provider ?? origin?.engine ?? provider(song);
  return providerName(author) ?? author;
}

/** Whether the app keeps a score that sheets can be made from. Whether it can read it is up to the backend. */
export function hasSheetScore(song: Song): boolean {
  if (isFlashSong(song)) return Boolean(flashResult(song)?.score?.trim());
  const { planned_score, abc } = song.result_meta ?? {};
  return provider(song) === "yue2" && [planned_score, abc].some(score => typeof score === "string" && score.trim() !== "");
}
