import type { Song } from "../types";
import { arrangeLyrics } from "./arrange-lyrics";
import { arrangeText } from "./arrange-messages";
import type { FlashScorePart } from "./types";
import { flashVersion, flashVersionKinds } from "./versions";

const MIN_FLASH_SECONDS = 5;
export const MAX_FLASH_SECONDS = 600;

/** What a new order of the sections means for length and lyrics. Both are suggestions for the form. */
export interface Arrangement {
  seconds: number;
  /** The text in the new order, undefined if it cannot be matched. Songs without words have null. */
  lyrics: string | null | undefined;
}

/** The planned length of the song changes by the sections that were added or left out, down to the shortest song. */
export function planArrangement(song: Song, parts: FlashScorePart[], order: number[]): Arrangement {
  const total = (indices: Iterable<number>) => [...indices].reduce((sum, index) => sum + parts[index].seconds, 0);
  const planned = flashVersion(song, "style", "en").params.duration ?? total(parts.keys());
  const words = flashVersionKinds(song).includes("lyrics") ? song.params.lyrics?.trim() : undefined;
  return {
    seconds: Math.max(MIN_FLASH_SECONDS, Math.round(planned + total(order) - total(parts.keys()))),
    lyrics: words ? arrangeLyrics(words, parts.map(part => part.name), order) : null,
  };
}

/** The form contents for a rearranged version, linked to the original like every other version. */
export function arrangedSong(song: Song, score: string, { seconds, lyrics }: Arrangement, language: string): Song {
  const version = flashVersion(song, "style", language);
  const text = lyrics ?? version.params.lyrics;
  const { plan_caption, plan_caption_prompt } = song.params.flash ?? {};
  return {
    ...version, title: song.title && arrangeText(language).song_title(song.title), lyrics: lyrics ?? version.lyrics,
    params: { ...version.params, lyrics: text, duration: seconds, flash: { ...version.params.flash, plan_caption, plan_caption_prompt, score } },
  };
}
