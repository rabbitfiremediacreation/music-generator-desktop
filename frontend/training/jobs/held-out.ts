import type { Job, LossPoint } from "./types";

/** Smaller differences between two steps are chance, as a share of the loss without the adapter. */
const NOTICEABLE = 0.003;

/** How the loss of the test recordings differs from the model without the adapter, as a share of it. */
export function heldOutChanges({ held_out: measured }: Job): LossPoint[] {
  const start = measured.find(([step]) => step === 0)?.[1];
  return start ? measured.map(([step, loss]) => [step, loss / start - 1]) : [];
}

/** The saved step that fits the test recordings best, once there are at least two to choose from. A step hardly better than the last one is not. */
export function bestStep(job: Job): number | undefined {
  const saved = heldOutChanges(job).filter(([step]) => job.checkpoints.includes(step));
  if (saved.length < 2) return undefined;
  const last = saved[saved.length - 1], lowest = saved.reduce((best, point) => point[1] < best[1] ? point : best);
  return last[1] - lowest[1] < NOTICEABLE ? last[0] : lowest[0];
}

/** The best step, if a finished training did not end with it. */
export function betterThanResult(job: Job): number | undefined {
  const best = bestStep(job);
  return job.status === "done" && best !== job.checkpoints.at(-1) ? best : undefined;
}
