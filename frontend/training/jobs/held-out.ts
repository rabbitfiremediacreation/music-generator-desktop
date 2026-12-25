import type { Job, LossPoint } from "./types";

/** How the loss of the test recordings differs from the model without the adapter, as a share of it. */
export function heldOutChanges({ held_out: measured }: Job): LossPoint[] {
  const start = measured.find(([step]) => step === 0)?.[1];
  return start ? measured.map(([step, loss]) => [step, loss / start - 1]) : [];
}

/** The saved step that fits the test recordings best, once there are at least two to choose from. */
export function bestStep({ checkpoints, held_out }: Job): number | undefined {
  const saved = held_out.filter(([step]) => checkpoints.includes(step));
  return saved.length > 1 ? saved.reduce((best, point) => point[1] < best[1] ? point : best)[0] : undefined;
}

/** The best step, if a finished training did not end with it. */
export function betterThanResult(job: Job): number | undefined {
  const best = bestStep(job);
  return job.status === "done" && best !== job.checkpoints.at(-1) ? best : undefined;
}
