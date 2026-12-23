import { queryOptions } from "@tanstack/react-query";
import { invoke } from "@tauri-apps/api/core";
import type { ModelSelection } from "../types";

/** Name of the setting that turns an engine on, and the beginning of its commands. */
export type LabsEngine = "labs_flash_vulkan" | "labs_acemusic_cpp";

/** Weights of acemusic.cpp for language model and DiT, named as in their files. */
export type Quantization = "BF16" | "Q8_0" | "Q6_K" | "Q5_K_M";

/** Official language models of the Vulkan engine, named as their folders. */
export type LanguageModel = "lm" | "lm-int8" | "lm-int4";

/** Which weights a command is about. Each engine has its own choice. */
export interface LabsVariant { quantization?: Quantization; language_model?: LanguageModel }

export interface LabsStatus {
  /** Passed back unchanged in the request of a song. */
  selection: ModelSelection;
  engine_revision: string;
  unavailable_reason: string | null;
  models_ready: boolean;
  total_bytes: number;
  missing_bytes: number;
  free_bytes: number | null;
  max_seconds: number;
}

async function command<T>(name: string, args?: object): Promise<T> {
  try { return await invoke<T>(name, { ...args }); }
  catch (error) { throw error instanceof Error ? error : new Error(String(error)); }
}

export const labsApi = {
  status: (engine: LabsEngine, variant: LabsVariant) => command<LabsStatus | null>(`${engine}_status`, variant),
  report: (engine: LabsEngine) => command<string | null>(`${engine}_report`),
  download: (engine: LabsEngine, variant: LabsVariant) => command<void>(`${engine}_download`, variant),
  cancelDownload: (selection: ModelSelection) => command<void>("cancel_model_download", { selection }),
};

// `null` means that this build does not offer the feature. Model changes refresh everything below "models".
export const labsStatusQuery = (engine: LabsEngine, variant: LabsVariant) =>
  queryOptions({ queryKey: ["models", engine, variant], queryFn: () => labsApi.status(engine, variant) });
// Library changes refresh everything below "song", so the report appears as soon as a run ends. The download refreshes it too.
export const labsReportQuery = (engine: LabsEngine) =>
  queryOptions({ queryKey: ["song", engine, "report"], queryFn: () => labsApi.report(engine) });
