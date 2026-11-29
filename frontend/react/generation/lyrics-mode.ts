import type { ModelAbilities } from "../../types";

export type LyricsMode = "instrumental" | "experimental-instrumental" | "automatic" | "custom";

export function allowedLyricsModes(abilities: ModelAbilities, automatic: boolean): LyricsMode[] {
  if (!abilities.lyrics) return [];
  const modes: LyricsMode[] = ["custom"];
  if (automatic) modes.push("automatic");
  if (abilities.instrumental) modes.push(abilities.instrumental_experimental ? "experimental-instrumental" : "instrumental");
  return modes;
}

export function resolveLyricsMode(choice: LyricsMode | undefined, modes: readonly LyricsMode[], required: boolean): LyricsMode {
  if (choice && modes.includes(choice)) return choice;
  return modes.length === 0 || (!required && modes.includes("instrumental")) ? "instrumental" : "custom";
}

export function isInstrumentalLyrics(lyrics: string): boolean {
  return /^\[instrumental\]$/i.test(lyrics.trim());
}

export function isInstrumentalMode(mode: LyricsMode): boolean {
  return mode === "instrumental" || mode === "experimental-instrumental";
}

export function hasLyricText(lyrics: string): boolean {
  return /[\p{L}\p{N}]/u.test(lyrics.replace(/\[[^\]\r\n]*\]/g, ""));
}

export function savedLyricsMode(lyrics: string, instrumental?: boolean, experimental?: boolean): LyricsMode {
  if (instrumental || isInstrumentalLyrics(lyrics)) return experimental ? "experimental-instrumental" : "instrumental";
  return lyrics.trim() ? "custom" : "automatic";
}

export function missingCustomLyrics(mode: LyricsMode, lyrics: string): boolean {
  return mode === "custom" && !hasLyricText(lyrics);
}
