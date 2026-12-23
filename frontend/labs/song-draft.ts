import type { FlashOptions } from "../flash/types";
import type { Generation } from "../types";
import type { LabsEngine, LabsStatus } from "./api";

export interface SongDraft {
  prompt: string;
  vocals: boolean;
  lyrics: string;
  /** Text of the number fields, so that they can be empty while the user types. */
  duration: string;
  seed: string;
  plan: FlashOptions;
}

/** What the form of an engine offers. */
export const songLimits: Record<LabsEngine, { minSeconds: number; automaticPlan: boolean }> = {
  labs_flash_vulkan: { minSeconds: 1, automaticPlan: false },
  labs_acemusic_cpp: { minSeconds: 5, automaticPlan: true },
};

const empty = { prompt: "", vocals: false, lyrics: "", seed: "" };

export function newDraft(engine: LabsEngine, language: string): SongDraft {
  if (engine === "labs_acemusic_cpp") return { ...empty, duration: "120", plan: {} };
  return { ...empty, duration: "30", plan: { bpm: 120, keyscale: "C major", timesignature: "4", language: language === "de" ? "de" : "en" } };
}

export function songRequest({ selection }: LabsStatus, { prompt, vocals, lyrics, duration, seed, plan }: SongDraft): Generation {
  return {
    model_selection: selection, prompt, instrumental: !vocals, lyrics: vocals ? lyrics : "",
    duration: Number(duration), seed: seed === "" ? -1 : Number(seed), variants: 1,
    flash: vocals ? plan : { ...plan, language: undefined },
  };
}
