import { isFlashSong } from "./flash/profile";
import { providerName, songModel } from "./song-model";
import { songUsage, type SongUsage } from "./song-usage";
import type { Song } from "./types";

export interface SongOrigin { family: string; model: string; flash: boolean; usage: SongUsage }

/** Model and terms of the recording a remix or extension builds on. Undefined unless the model is another, known one. */
export function songOrigin(song: Song, language: string, translate: (key: string) => string): SongOrigin | undefined {
  const origin = song.params.remix?.origin;
  if (!origin) return undefined;
  const source = { engine: origin.engine, params: { model_selection: origin.model_selection }, result_meta: { output_usage: origin.output_usage } };
  const model = songModel(source).name;
  if (!model) return undefined;
  const family = providerName(origin.model_selection?.provider ?? origin.engine ?? "") ?? model;
  return { family, model, flash: isFlashSong(source), usage: songUsage(source, language, translate) };
}
