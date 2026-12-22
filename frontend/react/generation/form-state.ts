import { isFlashSong } from "../../flash/profile";
import { hasGenerationText } from "../../generation-limits";
import { samplingForSong } from "../../song-sampling";
import { extractStyleTags } from "../../style-tags";
import type { GenerationFormPreferences, ModelSelection, Song } from "../../types";
import { savedLyricsMode, type LyricsMode } from "./lyrics-mode";

export const DEFAULT_PREFERENCES: GenerationFormPreferences = { duration: 90, bpm: 0, inference_steps: 30, lm_temperature: 0.85, variants: 2 };
export const VOCAL_LANGUAGES = ["en", "de", "fr", "es", "it", "pt", "ja", "ko", "zh", "ru"];
export type KeySelection = string | { note: string; harmony: string };

export interface FormValues extends GenerationFormPreferences {
  title: string; prompt: string; style: string; lyrics: string; lyricsMode?: LyricsMode;
  vocal_language: string; keyscale: KeySelection; timesignature: string; seed: string; generated: boolean;
  cfg_scale?: number;
}
export const INITIAL_VALUES: FormValues = { ...DEFAULT_PREFERENCES, title: "", prompt: "", style: "", lyrics: "", vocal_language: "en", keyscale: "", timesignature: "", seed: "", generated: false };
export function keyscaleForRequest(key: KeySelection): string {
  if (typeof key === "string") return key;
  return key.note && key.harmony ? `${key.note} ${key.harmony}` : "";
}
function analyzedBpm(value: unknown, previous: number): number {
  if ((typeof value !== "number" && typeof value !== "string") || String(value).trim() === "") return previous;
  const bpm = Number(value);
  if (!Number.isFinite(bpm)) return previous;
  const rounded = Math.round(bpm);
  return rounded <= 50 ? 0 : Math.min(200, rounded);
}
export function numericValues(values: FormValues): GenerationFormPreferences {
  return { duration: values.duration, bpm: values.bpm, inference_steps: values.inference_steps, lm_temperature: values.lm_temperature, variants: values.variants };
}
export function songValues(song: Song, selection: ModelSelection | null): FormValues {
  const p = song.params;
  const lyricsMode = savedLyricsMode(p.lyrics ?? "", p.instrumental, p.generation_profile?.capabilities?.instrumental_experimental || song.result_meta?.instrumental_experimental === true);
  const sampling = samplingForSong(p, selection ?? undefined);
  const captionWasDescription = song.output_kind === "midi" || p.model_selection?.provider === "minimax-music3" || isFlashSong(song);
  const useSavedCaption = captionWasDescription && !hasGenerationText(p.prompt ?? "", p.style ?? "");
  return {
    ...INITIAL_VALUES, ...sampling,
    title: song.title || "",
    style: p.style ?? (captionWasDescription ? "" : p.caption ?? ""),
    prompt: useSavedCaption ? p.caption || song.caption : p.prompt ?? "",
    lyricsMode, lyrics: lyricsMode === "custom" ? p.lyrics ?? "" : "",
    duration: Math.min(600, Math.max(10, p.duration || 90)),
    bpm: !p.bpm || p.bpm <= 50 ? 0 : Math.min(200, p.bpm),
    lm_temperature: Math.min(1.5, Math.max(0.3, sampling.lm_temperature)),
    vocal_language: p.vocal_language === "" || (p.vocal_language && VOCAL_LANGUAGES.includes(p.vocal_language)) ? p.vocal_language : "en",
    keyscale: p.keyscale || "", timesignature: ["4", "3", "6", "2"].includes(p.timesignature || "") ? p.timesignature! : "",
    seed: String(p.seed ?? song.seed ?? ""), variants: 1,
    cfg_scale: p.cfg_scale,
  };
}
export function analyzedValues(previous: FormValues, analysis: Record<string, unknown>, microphone: boolean): FormValues {
  const hasVocals = String(analysis.lyrics || "").replace(/\[[^\]]*\]/g, "").trim().length > 0;
  const have = previous.style.split(",").map(value => value.trim()).filter(Boolean), low = new Set(have.map(value => value.toLowerCase()));
  const add = microphone ? [] : extractStyleTags(String(analysis.caption || ""), hasVocals).filter(value => !low.has(value.toLowerCase()));
  const vocal = String(analysis.vocal_language || "").toLowerCase();
  return { ...previous, prompt: String(analysis.caption ?? analysis.prompt ?? ""), generated: false, lyricsMode: hasVocals ? "automatic" : "instrumental", lyrics: "", style: [...have, ...add].join(", "), bpm: analyzedBpm(analysis.bpm, previous.bpm), duration: !microphone && Number(analysis.duration) ? Math.min(600, Math.max(10, Math.round(Number(analysis.duration) / 5) * 5)) : previous.duration, keyscale: String(analysis.keyscale || ""), timesignature: ["4", "3", "6", "2"].includes(String(analysis.timesignature || "")) ? String(analysis.timesignature) : "", vocal_language: hasVocals && VOCAL_LANGUAGES.includes(vocal) ? vocal : previous.vocal_language };
}
