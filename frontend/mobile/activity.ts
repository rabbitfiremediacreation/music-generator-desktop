import type { Queue } from "../types";

type RunningJob = Queue["running"][number];
export type QueueWork = "separating" | "exporting";

const work: Partial<Record<RunningJob["kind"], QueueWork>> = { separation: "separating", export: "exporting" };

/**
 * Splits the running queue job into a song or its new rendition, which shows generation progress,
 * and other work such as track separation or export, which only names what runs.
 */
export function queueActivity(queue: Pick<Queue, "running"> | null | undefined): { song?: RunningJob; work?: QueueWork } {
  const running = queue?.running?.[0];
  if (!running) return {};
  return running.kind === "song" || running.kind === "quality" ? { song: running, work: undefined } : { song: undefined, work: work[running.kind] };
}
