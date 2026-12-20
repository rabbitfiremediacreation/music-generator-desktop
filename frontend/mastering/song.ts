import type { Song } from "../types";

const pendingStates = ["queued", "separating", "rendering"];

/** Every finished song with a recording can be mastered, no matter which engine made it. */
export const canMaster = (song: Song) => song.status === "done" && song.output_kind !== "midi" && !song.audio_missing;

export const isMastering = (song: Song) => pendingStates.includes(song.master?.status ?? "");

/** Only true when the song was requested without vocals, not when they are merely hard to hear. */
export const isInstrumental = (song: Song) => song.params.instrumental === true || song.lyrics === "[Instrumental]";
