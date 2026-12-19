import { songDuration } from "../song-result";
import type { ReuseFocus, Song } from "../types";
import { flashText } from "./messages";
import { reusedFlashOptions } from "./options";
import { flashResult, isFlashSong } from "./profile";

/** A version needs the score of a finished song; new lyrics also need a melody that was sung. */
export function flashVersionKinds(song: Song): ReuseFocus[] {
  if (song.status !== "done" || !isFlashSong(song) || !flashResult(song)?.score?.trim()) return [];
  return song.params.instrumental || song.lyrics === "[Instrumental]" ? ["style"] : ["style", "lyrics"];
}

/** A new ending must keep at least one second and start before the end of the recording. */
export function retakeDuration(song: Song) {
  const duration = songDuration(song);
  return song.status === "done" && isFlashSong(song) && flashResult(song)?.session_id && duration && duration > 1 ? duration : null;
}

export const canMakeFlashVersion = (song: Song) => flashVersionKinds(song).length > 0 || retakeDuration(song) !== null;

/**
 * The form contents for a new version over the score of a song, linked to that song.
 * The planned length belongs to the score, and a new seed leaves room for a different recording.
 * A remix gets a new style, so a description of the old one leaves the plan.
 * A language set for the old lyrics may not fit the new ones.
 */
export function flashVersion(song: Song, focus: ReuseFocus, language: string): Song {
  const title = song.title && (focus === "lyrics" ? flashText(language).version_lyrics_title(song.title) : `${song.title} (Remix)`);
  const flash = { ...reusedFlashOptions(song, true), auto_duration: undefined, source_song_id: song.id };
  if (focus === "lyrics") flash.language = undefined;
  else Object.assign(flash, { plan_caption: undefined, plan_caption_prompt: undefined });
  const duration = Math.ceil(flashResult(song)?.plan?.duration ?? songDuration(song) ?? song.params.duration ?? 0) || undefined;
  return { ...song, title, params: { ...song.params, flash, duration, seed: -1, variants: 1 } };
}
