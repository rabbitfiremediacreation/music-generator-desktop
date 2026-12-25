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
  | "training_jobs_title" | "training_earlier" | "training_no_trainer" | "training_model" | "training_length"
  | "training_length_short" | "training_length_normal" | "training_length_long" | "training_begin"
  | "training_waits" | "training_memory" | "training_memory_warning" | "training_memory_tight" | "training_disk_space"
  | "training_not_installed" | "training_weights_missing" | "training_options" | "training_running" | "training_not_stopped"
  | "training_job_missing" | "training_adapter_missing" | "training_license_ace_step"
  | "training_license_stable_audio_3" | "training_advanced" | "training_option_steps" | "training_option_rank"
  | "training_option_alpha" | "training_option_learning_rate" | "training_option_batch_size"
  | "training_option_seed" | "training_option_checkpoint_every" | "training_status_queued"
  | "training_status_running" | "training_status_stopping" | "training_status_stopped" | "training_status_done"
  | "training_status_failed" | "training_phase_prepare" | "training_phase_cache" | "training_phase_train"
  | "training_queued_hint" | "training_running_hint" | "training_done_hint" | "training_stop"
  | "training_resume" | "training_restart" | "training_restart_sure" | "training_delete_job"
  | "training_delete_job_sure" | "training_checkpoints" | "training_course" | "training_loss_hint"
  | "training_held_out_hint" | "training_nothing_held_out" | "training_error_invalid_request"
  | "training_error_base_missing" | "training_error_base_mismatch" | "training_error_audio_unreadable"
  | "training_error_audio_too_long" | "training_error_checkpoint_mismatch"
  | "training_error_accelerator_missing" | "training_error_out_of_memory" | "training_error_training_diverged"
  | "training_error_training_failed" | "queue_training" | "desktop_progress_training_prepare"
  | "desktop_progress_training_cache" | "desktop_progress_training_train";

/** Texts for trainings: the form, their states, and everything that can go wrong. */
export type JobTexts = Record<Key, string> & {
  training_minimum_memory: (size: string) => string;
  training_weights_download: (size: string) => string;
  training_steps: (steps: string) => string;
  training_passes: (passes: string) => string;
  training_space: (needed: string, free: string) => string;
  training_duration: (time: string) => string;
  training_peak_memory: (size: string) => string;
  training_error_clip: (clip: string) => string;
  training_loss_point: (step: string, loss: string) => string;
  training_loss_chart: (firstLoss: string, firstStep: string, lastLoss: string, lastStep: string) => string;
  training_held_out_point: (step: string, change: string) => string;
  training_held_out_chart: (best: string, bestStep: string, last: string, lastStep: string) => string;
  training_better_step: (step: string) => string;
  training_delete_dataset_jobs_sure: (name: string, count: number) => string;
};

const texts: Record<Language, JobTexts> = { de, en, es, fr, it, pt, tr, pl, ru, uk, ja, zh };
for (const [language, values] of Object.entries(texts)) Object.assign(I18N[language as Language], values);
