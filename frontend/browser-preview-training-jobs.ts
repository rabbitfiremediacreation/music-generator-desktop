import { previewAdapters, previewNeutral, previewSamples } from "./browser-preview-adapters";
import { isPending } from "./training/adapters/types";
import type { Dataset } from "./training/types";
import type { LoraAdapter, Queue } from "./types";
import type { Check, Job, Length, LossPoint, Options, Trainer } from "./training/jobs/types";

type Handler = (args: Record<string, unknown>) => unknown;
const GIB = 1024 ** 3;

const passes: [Length, number, number][] = [["short", 25, 100], ["normal", 50, 250], ["long", 100, 500]];
const lengths = (clips: number, rank: number, alpha: number): Trainer["lengths"] => passes.map(([length, times, fewest]) => {
  const steps = Math.max(fewest, clips * times);
  return { length, options: { rank, alpha, steps, learning_rate: 0.0001, batch_size: 1, seed: 42, checkpoint_every: Math.max(50, steps / 5) } };
});
const trainers = (clips: number): Trainer[] => [
  { id: "ace-step", name: "ACE-Step 1.5 SFT", license: "training_license_ace_step", minimum_memory: 16 * GIB, lengths: lengths(clips, 32, 64) },
  { id: "ace-step-xl", name: "ACE-Step 1.5 XL SFT", license: "training_license_ace_step", minimum_memory: 32 * GIB, lengths: lengths(clips, 32, 64) },
  { id: "stable-audio-3", name: "Stable Audio 3 Small Music", license: "training_license_stable_audio_3", minimum_memory: null, lengths: lengths(clips, 16, 16) },
];

/** Falls quickly at first and then jitters, like the loss of a real training. */
const curve = (steps: number, until: number): LossPoint[] => Array.from({ length: 60 }, (_, index): LossPoint => {
  const step = Math.round(steps * (index + 1) / 60);
  return [step, 0.24 + 0.5 * Math.exp(-index / 14) + 0.03 * Math.sin(index * 2.3)];
}).filter(([step]) => step <= until);

/** Falls while the style is learned and rises once the recordings are known by heart. */
const heldOut = (steps: number[]): LossPoint[] => steps.map(step => [step, 0.87 - 0.13 * (1 - Math.exp(-step / 45)) + 0.0000006 * step ** 2]);

function job(patch: Partial<Job> & { options: Options }): Job {
  return {
    id: crypto.randomUUID(), dataset_id: "demo-ready", trainer: "ace-step", trainer_name: "ACE-Step 1.5 SFT", status: "queued", phase: null,
    completed: 0, total: 0, error: null, error_clip: null, seconds: 0, peak_memory_bytes: null,
    created_at: new Date().toISOString(), finished_at: null, checkpoints: [], losses: [], held_out: [], samples: [],
    license: "training_license_ace_step", ...patch,
  };
}

/** The queue while a comparison is made. */
function comparisonQueue(jobs: Job[], count: number, caption: string): Queue | null {
  const samples = jobs.flatMap(job => job.samples), running = samples.find(({ status }) => status === "running");
  return running ? {
    running: [{ id: running.id, caption, message: null, kind: "comparison" }], active: true, library: { count, bytes: 0 },
    queued: samples.filter(({ status }) => status === "queued").length,
    progress: { job_id: running.id, phase: "generation", sequence: 1, elapsed_seconds: 9, step: 5, total_steps: 8,
      overall_percent: 60, estimated_remaining_seconds: 6 },
  } : null;
}

/** The queue while a training runs, with the remaining time that the header and the training show. */
export function previewTrainingQueue(jobs: Job[], count: number, dataset: string): Queue | null {
  const training = jobs.find(({ status }) => status === "running");
  if (!training) return comparisonQueue(jobs, count, dataset);
  const { id, trainer_name, completed, total } = training;
  return {
    running: [{ id, caption: trainer_name, message: null, kind: "training" }], active: true, library: { count, bytes: 0 },
    queued: jobs.filter(({ status }) => status === "queued").length,
    progress: { job_id: id, phase: "training_train", sequence: 1, elapsed_seconds: 1690, step: completed, total_steps: total,
      overall_percent: 100 * completed / total, estimated_remaining_seconds: 1035 },
  };
}

/** A computer with all trainers and one finished training that was compared. `?trainers=none` shows it without trainers. */
export function previewJobs(dataset: (id: unknown) => Dataset, keepLora: (adapter: LoraAdapter) => LoraAdapter): Record<string, Handler> {
  const none = new URLSearchParams(location.search).get("trainers") === "none";
  const example = trainers(3)[0];
  let jobs: Job[] = none ? [] : [job({
    trainer: example.id, trainer_name: example.name, options: example.lengths[1].options, status: "done", phase: "train", completed: 250, total: 250,
    seconds: 512, peak_memory_bytes: 5.6 * GIB, created_at: "2026-12-20T18:12:00Z", finished_at: "2026-12-20T18:21:00Z",
    checkpoints: [50, 100, 150, 200, 250], losses: curve(250, 250), held_out: heldOut([0, 50, 100, 150, 200, 250]), license: example.license,
    samples: previewSamples(dataset("demo-ready"), { steps: [150, 250], strength: 1, neutral: previewNeutral }),
  })];
  const find = (id: unknown) => jobs.find(item => item.id === id)!;
  const clips = (id: unknown) => dataset(id).recordings.filter(({ split }) => split === "train").reduce((sum, item) => sum + item.clips.length, 0);
  const run = (item: Job) => {
    const measured = item.trainer.startsWith("ace-step") && dataset(item.dataset_id).recordings.some(({ split }) => split === "held_out");
    const { steps, checkpoint_every } = item.options, completed = Math.round(steps * 0.62);
    const checkpoints = Array.from({ length: Math.floor(completed / checkpoint_every) }, (_, index) => (index + 1) * checkpoint_every);
    Object.assign(item, { status: "running", phase: "train", completed, total: steps, error: null, checkpoints, losses: curve(steps, completed),
      held_out: measured ? heldOut([0, ...checkpoints]) : [] });
  };
  return {
    ...previewAdapters(find, dataset, keepLora),
    training_stop_samples: args => {
      const stopped = jobs.flatMap(item => item.samples).filter(sample => (args.samples as string[]).includes(sample.id) && isPending(sample));
      for (const sample of stopped) sample.status = "cancelled";
    },
    training_trainers: args => none ? [] : trainers(clips(args.dataset)),
    training_check: (args): Check => ({
      problems: [...(dataset(args.dataset).ready ? [] : ["training_not_ready"])], warnings: [],
      required_bytes: 1.6 * GIB, free_bytes: 312 * GIB, download_bytes: 0,
    }),
    training_jobs: args => jobs.filter(item => item.dataset_id === args.dataset),
    training_start: args => {
      const trainer = trainers(1).find(({ id }) => id === args.trainer)!;
      const started = job({ dataset_id: String(args.dataset), trainer: trainer.id, trainer_name: trainer.name,
        license: trainer.license, options: args.options as Options });
      if (!jobs.some(item => item.status === "running")) run(started);
      jobs = [started, ...jobs];
      return started.id;
    },
    training_stop: args => { find(args.id).status = "stopped"; return true; },
    training_resume: args => run(find(args.id)),
    training_restart: args => run(find(args.id)),
    training_delete_job: args => { jobs = jobs.filter(item => item.id !== args.id); },
  };
}
