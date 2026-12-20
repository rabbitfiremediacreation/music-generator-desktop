import type { Song } from "../types";

/** One recording of a song: the original or its master. */
export interface SongVersion {
  /** Changes whenever the recording would sound different. */
  key: string;
  master: boolean;
  /** Playback gain that lowers the louder version, so that a comparison reveals the sound and not the loudness. */
  level: number;
}

/** Songs play their finished master unless the listener chose the original. */
export const playsMaster = (song: Song) => Boolean(song.master_active && song.master?.result);

/** The file type an unconverted export has. Masters are always WAV files. */
export const heardExtension = (song: Song) => playsMaster(song) ? "wav" : song.file?.split(".").pop();

/** Every version of the song. The one the listener hears comes first. */
export function songVersions(song: Song): SongVersion[] {
  const result = song.master?.result, { loudness_before: original, loudness_after: master } = result ?? {};
  const quieter = original == null || master == null ? null : Math.min(original, master);
  const level = (loudness?: number | null) => quieter == null || loudness == null ? 1 : 10 ** ((quieter - loudness) / 20);
  const versions = [{ key: JSON.stringify([song.file]), master: false, level: level(original) }];
  if (result) versions.push({ key: JSON.stringify([song.file, song.master?.finished_at]), master: true, level: level(master) });
  return playsMaster(song) ? versions.reverse() : versions;
}

/** Whether both states of a song offer the same recordings at the same levels and play the same one. */
export const sameVersions = (song: Song, other: Song) => JSON.stringify(songVersions(song)) === JSON.stringify(songVersions(other));

/** Whether both states of a song offer the same recordings, no matter which one plays. */
export const sameRecordings = (song: Song, other: Song) => recordings(song) === recordings(other);
const recordings = (song: Song) => songVersions(song).map(version => version.key).sort().join();
