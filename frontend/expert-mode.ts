import source from "../models/catalog.json";
import type { CatalogProfile, ModelSelection, Settings, SettingsPatch } from "./types";

export function bundledProfile(selection: ModelSelection | null | undefined) {
  if (!selection) return undefined;
  const profiles = (source as { profiles?: Omit<CatalogProfile, "available">[] }).profiles;
  return profiles?.find(profile => profile.selection.provider === selection.provider &&
    profile.selection.synthesis === selection.synthesis && profile.selection.language === selection.language);
}

/** Starter models that fit the RAM stay usable even when the GPU makes a smaller one the recommendation. */
export function allowedProfiles(source: { recommended_profiles?: ModelSelection[]; starter_profiles?: ModelSelection[] }): ModelSelection[] {
  return [...(source.recommended_profiles ?? []), ...(source.starter_profiles ?? [])];
}

// Studio runtime availability is checked separately by the generation policy.
export function modelAllowed(selection: ModelSelection | undefined, expertMode: boolean, allowed: readonly ModelSelection[]): boolean {
  if (!selection || expertMode) return true;
  const profile = bundledProfile(selection);
  if (profile) return !profile.expert_only;
  return allowed.some(profile =>
    profile.provider === selection.provider && profile.synthesis === selection.synthesis && profile.language === selection.language);
}

export function modelLabel(file: string, expertMode: boolean): string {
  if (!expertMode && source.basic_models.synthesis.includes(file)) return file.includes("-xl-") ? "XL" : "Standard";
  if (!expertMode) return file.match(/-(0\.6B|1\.7B|4B)-/)?.[1] || file;
  return file.replace(/\.gguf$/, "").replace(/^acestep-v15-/, "").replace(/^acestep-5Hz-lm-/, "LM ");
}

export function modelErrorText(error: unknown, translate: (key: string, ...args: string[]) => string): string {
  const raw = error instanceof Error ? error.message : String(error);
  const [, verifyKey, file] = raw.match(/^(model_verify_(?:damaged|missing)):(.+)$/) ?? [];
  if (verifyKey) return translate(verifyKey, file);
  if (raw.startsWith("vision_")) return translate(raw === "vision_invalid_result" ? "vision_failed" : raw);
  if (raw.startsWith("flash_") || raw.startsWith("acemusic_cpp_") || raw.startsWith("lora_") || raw.startsWith("text_budget_") || raw.startsWith("master_curve_") || raw.startsWith("effect_") || raw.startsWith("training_")) return translate(raw);
  const message = raw === "Open the ModelPicker and download or verify the selected models first" ? "model_setup_required" : raw;
  return [
    "expert_mode_required", "model_setup_required", "text2midi_runtime_required", "model_remove_active", "model_remove_queued",
    "model_remove_unsafe", "model_remove_use_profile", "hf_download_auth", "hf_token_read_failed", "engine_install_required",
    "extend_source_format", "extend_source_duration", "extend_transition_invalid", "extend_result_invalid", "extend_result_silent", "extend_result_silent_older_gpu",
    "stem_engine_missing", "stem_model_missing", "master_running", "master_format", "master_tracks_missing", "master_preview_failed",
    "media_folder_missing",
  ].includes(message) ? translate(message) : message;
}

// Send only edits so an Expert Mode toggle can be saved during an active generation.
export function settingsChanges(before: Settings, values: SettingsPatch): SettingsPatch {
  return Object.fromEntries(Object.entries(values).filter(([key, value]) =>
    before[key as keyof Settings] !== value));
}
