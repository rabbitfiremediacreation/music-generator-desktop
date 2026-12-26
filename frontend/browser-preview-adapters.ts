import { previewAudio } from "./browser-preview-audio";
import type { ComparisonRequest, Sample } from "./training/adapters/types";
import type { Dataset } from "./training/types";
import type { Job } from "./training/jobs/types";
import type { LoraAdapter } from "./types";

type Handler = (args: Record<string, unknown>) => unknown;
const bases: Record<string, string> = { "ace-step": "acestep-v15-sft", "ace-step-xl": "acestep-v15-xl-sft", "stable-audio-3": "stable-audio-3-small-music" };
export const previewNeutral = "A calm instrumental with piano, warm bass and light drums";

function heldOut({ recordings }: Dataset) {
  const recording = recordings.find(({ split }) => split === "held_out");
  return recording ? { recording: recording.name, caption: recording.clips[0].caption } : null;
}

/** The pieces of a comparison. The first `finished` ones are done and the next one is being made. */
export function previewSamples(dataset: Dataset, { steps, strength, neutral }: ComparisonRequest, finished = Infinity): Sample[] {
  const prompts: [Sample["prompt"], string | undefined][] = [["held_out", heldOut(dataset)?.caption], ["neutral", neutral]];
  const versions = [null, ...[...steps].sort((a, b) => a - b)];
  return prompts.flatMap(([prompt, caption]) => caption ? versions.map(step => ({ prompt, caption, step })) : [])
    .map((sample, index): Sample => ({
      ...sample, id: crypto.randomUUID(), strength: sample.step === null ? null : strength, error: null,
      status: index < finished ? "done" : index === finished ? "running" : "queued",
    }));
}

function adapter({ trainer, options }: Job, step: number, name: string): LoraAdapter {
  const id = trainer.length.toString(16).padStart(2, "0").repeat(28) + step.toString(16).padStart(8, "0");
  return {
    id, source: { repository: name, revision: id, directory: "", local: true }, base: bases[trainer], base_revision: null, bytes: 21 * 1024 ** 2, verified: true,
    license: trainer === "stable-audio-3" ? "Stability AI Community License" : null,
    trained: { trainer, step, rank: options.rank, alpha: options.alpha, trigger: "copperwave" },
  };
}

/** Taking over adapters and comparing them, without any models. A new comparison stops halfway. */
export function previewAdapters(find: (job: unknown) => Job, dataset: (id: unknown) => Dataset, keep: (adapter: LoraAdapter) => LoraAdapter): Record<string, Handler> {
  return {
    training_take_over: args => keep(adapter(find(args.job), Number(args.step), String(args.name))),
    training_comparison_offer: args => ({ problem: null, held_out: heldOut(dataset(find(args.job).dataset_id)) }),
    training_compare: args => {
      const job = find(args.job);
      job.samples = previewSamples(dataset(job.dataset_id), args.request as ComparisonRequest, 2);
    },
    training_delete_comparison: args => { find(args.job).samples = []; },
    training_sample_audio: () => URL.createObjectURL(new Blob([previewAudio(30)], { type: "audio/wav" })),
  };
}
