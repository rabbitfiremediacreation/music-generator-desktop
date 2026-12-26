import { I18N } from "../../i18n.js";
import type { Language } from "../../locales";
import { de } from "./locales/de";
import { en } from "./locales/en";
import { es } from "./locales/es";
import { fr } from "./locales/fr";
import { it } from "./locales/it";
import { pt } from "./locales/pt";
import { tr } from "./locales/tr";
import { pl } from "./locales/pl";
import { ru } from "./locales/ru";
import { uk } from "./locales/uk";
import { ja } from "./locales/ja";
import { zh } from "./locales/zh";

type Key =
  | "training_result" | "training_recommended" | "training_take" | "training_take_result" | "training_take_title" | "training_take_name"
  | "training_compare" | "training_compare_hint" | "training_compare_steps" | "training_strength"
  | "training_strength_hint" | "training_no_held_out" | "training_compare_held_out" | "training_neutral" | "training_compare_start"
  | "training_compare_private" | "training_compare_new" | "training_compare_replaces" | "training_compare_delete"
  | "training_compare_delete_sure" | "training_comparison_steps" | "training_comparison_model"
  | "training_without_adapter" | "training_compare_versions" | "training_sample_failed" | "queue_comparison"
  | "lora_ambiguous_base" | "lora_own_title" | "lora_own_hint" | "lora_own_file" | "lora_own_folder";

/** Texts for adapters of the user's own trainings: taking them over, comparing them and choosing files. */
export type AdapterTexts = Record<Key, string> & {
  training_step: (step: string) => string;
  training_take_step: (step: string) => string;
  training_take_hint: (model: string) => string;
  training_take_chosen: (name: string) => string;
  training_taken: (name: string, model: string) => string;
  training_held_out: (recording: string) => string;
  training_compare_count: (count: number) => string;
  training_compare_progress: (done: number, total: number) => string;
  training_trigger_note: (word: string) => string;
  training_origin_note: (step: string, rank: number, alpha: number) => string;
  lora_own_added: (name: string, base: string) => string;
};

const texts: Record<Language, AdapterTexts> = { de, en, es, fr, it, pt, tr, pl, ru, uk, ja, zh };
for (const [language, values] of Object.entries(texts)) Object.assign(I18N[language as Language], values);
