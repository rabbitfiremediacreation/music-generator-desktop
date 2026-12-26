import type { Bootstrap, CatalogProfile, ModelSelection } from "./types";

/** Whether a new user has to pick a model of this kind before creating songs. */
export type ModelNeed = "one" | "optional";
export type ModelPurpose = "song" | "instrumental" | "cover" | "clip" | "sfx" | "midi";

type Translate = (key: string, ...args: (string | number)[]) => string;

export const modelPurposes: Readonly<Record<ModelPurpose, { need: ModelNeed; label: string; hint: string }>> = {
  song: { need: "one", label: "purpose_song", hint: "purpose_song_hint" },
  instrumental: { need: "one", label: "purpose_instrumental", hint: "purpose_instrumental_hint" },
  cover: { need: "optional", label: "purpose_cover", hint: "purpose_cover_hint" },
  clip: { need: "optional", label: "purpose_clip", hint: "purpose_clip_hint" },
  sfx: { need: "optional", label: "stem_role_fx", hint: "purpose_sfx_hint" },
  midi: { need: "optional", label: "purpose_midi", hint: "purpose_midi_hint" },
};

/** The settings pages that manage models. Their descriptions say what the models are for. */
export const settingsPageNeeds: Readonly<Partial<Record<string, ModelNeed>>> = {
  models: "one", llm: "optional", cover_art: "optional", stems: "optional",
};

export const providerPurposes: Readonly<Partial<Record<string, ModelPurpose>>> = {
  "ace-step": "song", "ace-music-flash": "song", heartmula: "song", "minimax-music3": "song", yue2: "song", diffrhythm2: "song",
  "stable-audio-3": "instrumental", "magenta-realtime-2": "instrumental", audiocraft: "instrumental",
  mulacover: "cover", "mimetic-a0": "clip", text2midi: "midi",
};

/** Stable Audio offers music and sound effects under one provider, so its effects model is told apart by name. */
export function modelPurpose({ provider, synthesis }: Pick<ModelSelection, "provider" | "synthesis">): ModelPurpose {
  return synthesis.includes("-sfx") ? "sfx" : providerPurposes[provider] ?? "song";
}

/** Explain an existing recommendation in one sentence. Mirrors `Hardware::gpu_memory` in `src-tauri/src/hardware.rs`. */
export function recommendationReason(hardware: Bootstrap["hardware"], t: Translate, bytes: (value: number) => string, profile?: CatalogProfile): string {
  const ram = bytes(hardware.ram_bytes);
  const ramDecides = profile
    ? !profile.platforms.some(platform => platform.os === hardware.platform && platform.minimum_vram_bytes)
    : hardware.platform === "macos" && !hardware.cpu_only;
  if (ramDecides) return t("recommended_for_ram", ram);
  if (hardware.vram_bytes && !hardware.cpu_only) return t("recommended_for_vram", bytes(hardware.vram_bytes), ram);
  return t("recommended_smallest");
}
