import { isFlashSong } from "./flash/profile";
import { providerName, songModel } from "./song-model";
import { songUsage, type SongUsage } from "./song-usage";
import type { RemixOrigin, Song } from "./types";

export interface SongOrigin { kind: "recording" | "score"; family: string; model: string; flash: boolean; usage: SongUsage }

/** Undefined unless the model behind the origin is known. */
function describe(kind: SongOrigin["kind"], origin: RemixOrigin | null | undefined, language: string, translate: (key: string) => string): SongOrigin | undefined {
  if (!origin) return undefined;
  const source = { engine: origin.engine, params: { model_selection: origin.model_selection }, result_meta: { output_usage: origin.output_usage } };
  const model = songModel(source).name;
  if (!model) return undefined;
  const family = providerName(origin.model_selection?.provider ?? origin.engine ?? "") ?? model;
  return { kind, family, model, flash: isFlashSong(source), usage: songUsage(source, language, translate) };
}

/** Models and terms of other models a song builds on: behind its recording and behind the score it follows. */
export function songOrigins(song: Song, language: string, translate: (key: string) => string): SongOrigin[] {
  const recording = song.params.remix?.origin;
  return [
    describe("recording", recording, language, translate),
    describe("score", song.params.score_origin ?? recording?.score, language, translate),
  ].filter(origin => origin !== undefined);
}
