import { songLabel } from "../song-result";
import type { Song } from "../types";

/** Title, key, tempo and metre, as they stand on top of a sheet. */
export function sheetHeader(song: Song, { key, tempo, metre }: { key: string; tempo: number; metre: string }, language: string, t: (key: string) => string): string[] {
  const bpm = tempo.toLocaleString(language, { maximumFractionDigits: 1 });
  return [songLabel(song), `${t("key")}: ${key} · Tempo: ${bpm} BPM · ${t("timesig")}: ${metre}`];
}
