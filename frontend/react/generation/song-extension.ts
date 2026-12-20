import { songDuration, songWavFormat } from "../../song-result";
import type { Song, SongExtension } from "../../types";

export const maxExtraSeconds = (duration: number | null) => Math.floor(600 - (duration ?? 1));
const DEFAULT_SECONDS = 30;
const suffix = (seconds: number) => ` (+${seconds} s)`;

/** Only update the generated duration suffix on reused versions. */
export function extensionTitle(name: string, seconds: number, reuse?: Song) {
  if (!reuse?.title) return name + suffix(seconds);
  const previous = suffix(reuse.params.remix?.extension?.seconds ?? DEFAULT_SECONDS);
  return reuse.title.endsWith(previous) ? reuse.title.slice(0, -previous.length) + suffix(seconds) : reuse.title;
}

/** Reused jobs hold the total target duration, even if rendering failed. */
export function extensionSourceDuration(song?: Song, reuse?: Song) {
  if (song) return songDuration(song);
  const params = reuse?.params;
  if (params?.remix?.mode !== "extend" || !params.duration) return null;
  return params.duration - (params.remix.extension?.seconds ?? DEFAULT_SECONDS);
}

export function initialExtension(duration: number | null, reuse?: Song): SongExtension {
  if (reuse) return reuse.params.remix?.extension ?? { seconds: DEFAULT_SECONDS, transition: "end" };
  return { seconds: Math.min(DEFAULT_SECONDS, maxExtraSeconds(duration)), transition: "auto" };
}

/** Keep the editable cut on a 10 ms grid, never beyond the final sample. */
export const lastCut = (duration: number) => Math.floor(duration * 100 + 1e-8) / 100;
export const maxCrossfade = (cut: number | undefined) => Math.min(2000, Math.round((cut ?? 2) * 1000));

/** Preserve drafts when switching modes but send only the active transition settings. */
export function extensionSettings(draft: SongExtension, duration: number | null): SongExtension {
  const { seconds, transition } = draft;
  if (transition === "end") return { seconds, transition };
  const cut = transition === "manual" ? draft.cut_seconds ?? lastCut(duration ?? 0) : undefined;
  const crossfade_ms = Math.min(draft.crossfade_ms ?? 200, maxCrossfade(cut));
  return { seconds, transition, crossfade_ms, ...(cut !== undefined ? { cut_seconds: cut } : {}) };
}

/** The backend reduces 24-bit recordings to 16 bits. Older songs can lack format metadata. The backend verifies the actual WAV before queueing. */
export function canExtendWav(song: Song): boolean {
  const duration = songDuration(song);
  if (maxExtraSeconds(duration) < 1) return false;
  const format = songWavFormat(song);
  if (format) return format.sampleRateHz === 48000 && format.channels === 2 && [16, 24].includes(format.bitsPerSample);
  const output = song.result_meta?.output_format ?? song.params.ace?.output_format;
  return output !== "wav32" && output !== "mp3";
}

const scalar = (value: unknown) => typeof value === "number" || typeof value === "string";

/** Prefer the finished take's musical context over values requested before generation. */
export function extensionContext({ params, result_meta: meta }: Song) {
  const bpm = [meta?.bpm, params.bpm].filter(scalar).map(Number)
    .find(value => Number.isInteger(value) && value > 0 && value <= 300);
  const keyscale = [meta?.keyscale, params.keyscale].find((value): value is string =>
    typeof value === "string" && /^[a-g][#b♯♭]?(?:m| major| minor)?$/i.test(value));
  const timesignature = [meta?.timesignature, params.timesignature].filter(scalar).map(String)
    .find(value => /^(?:[234](?:\/4)?|6(?:\/8)?)$/.test(value))?.[0];
  return { bpm, keyscale, timesignature };
}
