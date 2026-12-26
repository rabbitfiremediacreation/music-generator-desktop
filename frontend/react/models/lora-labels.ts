import { I18N } from "../../i18n.js";
import { FLASH_PROVIDER } from "../../flash/profile";
import { familyName } from "../../model-browser";
import type { CatalogModel, LoraAdapter, ModelCatalog, ModelSelection } from "../../types";

/** The catalog entry of the selected ACE-Step sound model. */
export function aceModel(catalog: ModelCatalog | undefined, selection: ModelSelection | null | undefined): CatalogModel | undefined {
  if (selection?.provider !== "ace-step") return undefined;
  return catalog?.models.find(file => file.file === selection.synthesis && file.role === "synthesis");
}

export function loraFamily(catalog: ModelCatalog | undefined, selection: ModelSelection | null | undefined): string | undefined {
  if (selection?.provider === "ace-music-flash") return selection.provider;
  if (selection?.provider === "yue2") return "YuE2-3B";
  if (selection?.provider === "diffrhythm2") return "diffrhythm2";
  if (selection?.provider === "audiocraft" && selection.synthesis === "musicgen-small") return "musicgen-small";
  if (selection?.provider === "minimax-music3" && selection.synthesis === "q4-0-q8-0-q4-0") return "MiniMax-Music3";
  if (selection?.provider === "stable-audio-3" && /-(?:f16|q8_0)$/.test(selection.synthesis)) {
    return selection.synthesis.replace(/-(?:f16|q8_0)$/, "");
  }
  if (selection?.provider === "heartmula" && /-(?:f16|q8_0)$/.test(selection.synthesis)) {
    return selection.synthesis.startsWith("heartmula-oss-3b-hny") ? "heartmula-hny" : "heartmula-oss-3b";
  }
  return aceModel(catalog, selection)?.family;
}

export function loraName(adapter: LoraAdapter): string {
  const { repository, directory, weights } = adapter.source;
  const suffix = directory.split("/").at(-1) || weights;
  return suffix ? `${repository} · ${suffix}` : repository;
}

/** The model an adapter belongs to, as the rest of the app calls it. */
export function loraBase({ base }: LoraAdapter): string {
  if (base === FLASH_PROVIDER) return "ACE Music v1 Flash";
  if (base === "acestep-v15-sft") return "ACE-Step 1.5 SFT";
  if (base === "acestep-v15-xl-sft") return "ACE-Step 1.5 XL SFT";
  return familyName(base ?? "");
}

export function loraTarget(adapter: LoraAdapter): string {
  if (adapter.base === "ace-music-flash") return "LM";
  if (adapter.base === "musicgen-small") return "Decoder";
  if (adapter.base?.startsWith("heartmula-")) return "Backbone";
  if (adapter.minimax_stage) return adapter.minimax_stage === "lm" ? "LM" : "DiT";
  return adapter.yue_stage === "ar_nar" ? "AR + NAR" : adapter.yue_stage?.toUpperCase() ?? "DiT";
}

const errors: Record<string, [string, string]> = {
  lora_invalid_source: ["Ungültige oder unvollständige LoRA-Quelle.", "The LoRA source is invalid or incomplete."],
  lora_incompatible: ["Der Adapter passt nicht zur gewählten Basis.", "The adapter is incompatible with the selected base."],
  lora_invalid_weights: ["Die Gewichte sind kein unterstützter LoRA-Adapter.", "The weights are not a supported LoRA adapter."],
  lora_missing: ["Die gespeicherte Adapterrevision fehlt oder ist beschädigt.", "The saved adapter revision is missing or damaged."],
  lora_in_use: ["Ein wartender oder laufender Auftrag verwendet diese Revision.", "A queued or running job uses this revision."],
  lora_scale_invalid: ["Die LoRA-Stärke muss zwischen 0 und 4 liegen.", "LoRA strength must be between 0 and 4."],
  lora_rebuild_runtime: ["Installiere das aktuelle experimentelle DiffRhythm-2-CUDA-Paket mit LoRA-Unterstützung.", "Install the current experimental DiffRhythm 2 CUDA package with LoRA support."],
  lora_musicgen_update_runtime: ["Aktualisiere die AudioCraft-Engine, um MusicGen-LoRAs zu verwenden.", "Update the AudioCraft engine to use MusicGen LoRAs."],
  lora_catalog_invalid: ["Der mitgelieferte LoRA-Katalog konnte nicht geladen werden.", "The bundled LoRA catalog could not be loaded."],
  lora_catalog_entry_unavailable: ["Dieser Katalogeintrag ist für das gewählte Profil nicht verfügbar.", "This catalog entry is unavailable for the selected profile."],
  lora_catalog_pin_mismatch: ["Die gepinnte Quelle weicht vom LoRA-Katalog ab. Der Download wurde abgebrochen.", "The pinned source differs from the LoRA catalog. The download was stopped."],
  lora_search_offline: ["Offline. Hugging Face ist derzeit nicht erreichbar.", "Offline. Hugging Face is currently unreachable."],
};

// Queued songs and new versions show the same reasons through the common translations.
const translations = (index: number) => Object.fromEntries(Object.entries(errors).map(([key, texts]) => [key, texts[index]]));
Object.assign(I18N.de, translations(0));
Object.assign(I18N.en, translations(1));

export function loraError(error: Error, language: string): string {
  return errors[error.message]?.[language === "de" ? 0 : 1] ?? error.message;
}
