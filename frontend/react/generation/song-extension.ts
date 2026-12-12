import { songDuration, songWavFormat } from "../../song-result";
import type { Song } from "../../types";

/** Older songs can lack format metadata. The backend verifies the actual WAV before queueing. */
export function canExtendWav(song: Song): boolean {
  const duration = songDuration(song);
  if (duration !== null && duration > 570) return false;
  const format = songWavFormat(song);
  if (format) return format.sampleRateHz === 48000 && format.channels === 2 && format.bitsPerSample === 16;
  const output = song.result_meta?.output_format ?? song.params.ace?.output_format;
  return output !== "wav24" && output !== "wav32" && output !== "mp3";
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
