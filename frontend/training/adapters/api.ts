import { queryOptions } from "@tanstack/react-query";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { LoraAdapter } from "../../types";
import type { ComparisonOffer, ComparisonRequest } from "./types";

export const adaptersApi = {
  takeOver: (job: string, step: number, name: string) => invoke<LoraAdapter>("training_take_over", { job, step, name }),
  offer: (job: string) => invoke<ComparisonOffer>("training_comparison_offer", { job }),
  compare: (job: string, request: ComparisonRequest) => invoke<void>("training_compare", { job, request }),
  stopSamples: (samples: string[]) => invoke<void>("training_stop_samples", { samples }),
  deleteComparison: (job: string) => invoke<void>("training_delete_comparison", { job }),
  sampleAudio: async (id: string) => convertFileSrc(await invoke<string>("training_sample_audio", { id })),
};

/** Shares the first key with the dataset, because its test recordings decide what is offered. */
export const offerQuery = (job: string) =>
  queryOptions({ queryKey: ["training", "comparison-offer", job], queryFn: () => adaptersApi.offer(job), staleTime: 0 });
/** A finished piece never changes. */
export const sampleAudioQuery = (id: string) =>
  queryOptions({ queryKey: ["training-sample", id], queryFn: () => adaptersApi.sampleAudio(id), staleTime: Infinity });
