import type { Sample } from "../adapters/types";

/** Trainings of a dataset, as `src-tauri/src/training/jobs` sends them. */
export type Length = "short" | "normal" | "long";
export type Status = "queued" | "running" | "stopping" | "stopped" | "done" | "failed";
export type Phase = "prepare" | "cache" | "train";
export const phases: Phase[] = ["prepare", "cache", "train"];

export interface Options {
  rank: number; alpha: number; steps: number; learning_rate: number;
  batch_size: number; seed: number; checkpoint_every: number;
}

/** An installed trainer with the lengths it offers for the dataset. `license` is the key of a text. */
export interface Trainer {
  id: string; name: string; license: string; minimum_memory: number | null;
  lengths: { length: Length; options: Options }[];
}

/** Problems and warnings are keys of texts. Only problems prevent the training. */
export interface Check {
  problems: string[]; warnings: string[]; required_bytes: number; free_bytes: number;
  /** The size of the weights that are missing in the models folder. */
  download_bytes: number;
}

export interface Job {
  id: string; dataset_id: string; trainer: string; trainer_name: string; options: Options; status: Status;
  /** `completed` of `total` belong to this phase. A total of 0 is not known yet. */
  phase: Phase | null; completed: number; total: number;
  error: string | null; error_clip: string | null;
  seconds: number; peak_memory_bytes: number | null;
  created_at: string; finished_at: string | null;
  checkpoints: number[]; losses: LossPoint[];
  /** The loss of the test recordings at saved steps. Step 0 is the model without the adapter. Empty if nothing was measured. */
  held_out: LossPoint[];
  /** The pieces of the listening comparison, in the order they are made. */
  samples: Sample[];
  /** The key of a text about the license of the adapters. */
  license: string | null;
}
export type LossPoint = [step: number, loss: number];

/** Whether the job waits in the queue or runs. */
export const isActive = ({ status }: Job) => status === "queued" || status === "running" || status === "stopping";
