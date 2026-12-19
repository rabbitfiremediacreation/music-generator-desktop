import type { Generation, Song } from "../types";
import { reusedFlashOptions } from "./options";

export const LONGEST_SECONDS = 600;
/** The model often ends a song a few seconds early, so a shorter extension may add nothing. */
const SHORTEST_EXTRA_SECONDS = 10;
const EXTRA_SECONDS = 30;
/** Far enough before the end to replace its fading out. */
const REWRITTEN_SECONDS = 10;

const isInstrumental = (song: Song) => song.params.instrumental === true || song.lyrics === "[Instrumental]";

export const shortestExtension = (duration: number) => Math.ceil(duration) + SHORTEST_EXTRA_SECONDS;
export const suggestedLength = (duration: number) => Math.min(Math.ceil(duration) + EXTRA_SECONDS, LONGEST_SECONDS);

/** Where the new music starts. A very short song keeps at least its first half. */
export const extensionStart = (duration: number) => Math.round(Math.max(duration - REWRITTEN_SECONDS, duration / 2) * 10) / 10;

/** The lyrics a sung song can go on with, or `null` for an instrumental. */
export const sungLyrics = (song: Song) => isInstrumental(song) ? null : song.lyrics ?? "";

/** Another version in the same group, with a new seed each time. */
const version = (song: Song): Generation => ({
  ...song.params, title: song.title ?? "", folder_id: song.folder_id, group_id: song.group_id, seed: -1, variants: 1, instrumental: isInstrumental(song),
});

/** Ask for a longer version of `song`. An own length also ends the model's free choice of one. */
export function extensionRequest(song: Song, duration: number, length: number, lyrics: string | null): Generation {
  const retake = { song_id: song.id, seconds: extensionStart(duration), extend: true };
  return {
    ...version(song), duration: length, ...(lyrics === null ? {} : { lyrics }),
    flash: { ...reusedFlashOptions(song), auto_duration: undefined, retake },
  };
}

/** Repeat the extension that made `song` from the same original. */
export const repeatedExtension = version;
