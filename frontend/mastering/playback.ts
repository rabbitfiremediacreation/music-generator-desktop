import type { Song } from "../types";

/** Songs play their finished master unless the listener chose the original. */
export const playsMaster = (song: Song) => Boolean(song.master_active && song.master?.result);

/** The file type an unconverted export has. Masters are always WAV files. */
export const heardExtension = (song: Song) => playsMaster(song) ? "wav" : song.file?.split(".").pop();

/** Lower the louder version so that a comparison reveals the sound and not the loudness. */
export function comparisonGain(song: Song): number {
  const { loudness_before: original, loudness_after: master } = song.master?.result ?? {};
  if (original == null || master == null) return 1;
  const heard = playsMaster(song) ? master : original;
  return 10 ** ((Math.min(original, master) - heard) / 20);
}
