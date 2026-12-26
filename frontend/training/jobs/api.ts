import { invoke } from "@tauri-apps/api/core";
import type { Check, Job, Options, Trainer } from "./types";

export const jobsApi = {
  trainers: (dataset: string) => invoke<Trainer[]>("training_trainers", { dataset }),
  check: (dataset: string, trainer: string, options: Options) => invoke<Check>("training_check", { dataset, trainer, options }),
  downloadWeights: (trainer: string) => invoke<void>("training_download_weights", { trainer }),
  list: (dataset: string) => invoke<Job[]>("training_jobs", { dataset }),
  start: (dataset: string, trainer: string, options: Options) => invoke<string>("training_start", { dataset, trainer, options }),
  stop: (id: string) => invoke<boolean>("training_stop", { id }),
  resume: (id: string) => invoke<void>("training_resume", { id }),
  restart: (id: string) => invoke<void>("training_restart", { id }),
  delete: (id: string) => invoke<void>("training_delete_job", { id }),
};
