import { I18N } from "../i18n.js";
import type { Language } from "../locales";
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
  | "workspace_training" | "training_intro" | "training_dataset" | "training_dataset_name" | "training_create"
  | "training_empty" | "training_ready" | "training_unfinished" | "training_back" | "training_delete_dataset"
  | "training_trigger" | "training_trigger_hint" | "training_import" | "training_drop" | "training_formats"
  | "training_files" | "training_folder" | "training_library" | "training_folder_empty" | "training_import_failed"
  | "training_recordings" | "training_few" | "training_edit" | "training_remove" | "training_remove_recording"
  | "training_recording_name" | "training_usage_right" | "training_right_choose" | "training_right_own"
  | "training_right_permission" | "training_right_public_domain" | "training_split" | "training_split_train"
  | "training_split_held_out" | "training_language" | "training_unknown" | "training_tempo" | "training_caption"
  | "training_caption_hint" | "training_lyrics" | "training_start" | "training_end" | "training_play"
  | "training_start_here" | "training_end_here" | "training_add_clip" | "training_remove_clip"
  | "training_section_seconds" | "training_split_clip" | "training_split_sure" | "training_issue_no_training_clip"
  | "training_issue_usage_right" | "training_issue_caption" | "training_issue_too_short" | "training_issue_too_long"
  | "training_flash_only" | "training_name" | "training_text_length" | "training_tempo_range" | "training_range"
  | "training_last_clip" | "training_section_length" | "training_duplicate" | "training_dataset_missing"
  | "training_recording_missing" | "training_clip_missing" | "training_audio_missing" | "training_audio_format"
  | "training_audio_length" | "training_file_size" | "training_too_many_files" | "training_not_ready"
  | "training_origin";

/** Texts for training datasets, and for what can go wrong with them. */
export type TrainingTexts = Record<Key, string> & {
  training_delete_dataset_sure: (name: string) => string;
  training_remove_recording_sure: (name: string) => string;
  training_summary: (count: number, length: string) => string;
  training_importing: (step: number, total: number, name: string) => string;
  training_library_add: (count: number) => string;
  training_open_points: (open: number, total: number) => string;
  training_clip: (number: number) => string;
  training_waveform: (from: string, to: string) => string;
};

const texts: Record<Language, TrainingTexts> = { de, en, es, fr, it, pt, tr, pl, ru, uk, ja, zh };
for (const [language, values] of Object.entries(texts)) Object.assign(I18N[language as Language], values);
