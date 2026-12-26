/** Listening comparisons, as `src-tauri/src/training/comparison` sends them. */
export type SampleStatus = "queued" | "running" | "done" | "error" | "cancelled";

/** One piece of a comparison. The original model has neither a step nor a strength. */
export interface Sample {
  id: string; prompt: "held_out" | "neutral"; step: number | null; strength: number | null;
  caption: string; status: SampleStatus; error: string | null;
}

/** What a comparison would use. `problem` is the key of a text. */
export interface ComparisonOffer { problem: string | null; held_out: { recording: string; caption: string } | null }
export interface ComparisonRequest { steps: number[]; strength: number; neutral: string }

export const isPending = ({ status }: Sample) => status === "queued" || status === "running";
