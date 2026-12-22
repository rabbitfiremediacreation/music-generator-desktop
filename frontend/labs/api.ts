import { queryOptions } from "@tanstack/react-query";
import { invoke } from "@tauri-apps/api/core";
import type { ModelSelection } from "../types";

export interface FlashVulkanStatus {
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

async function command<T>(name: string, args?: Record<string, unknown>): Promise<T> {
  try { return await invoke<T>(name, args); }
  catch (error) { throw error instanceof Error ? error : new Error(String(error)); }
}

export const flashVulkanApi = {
  status: () => command<FlashVulkanStatus | null>("labs_flash_vulkan_status"),
  report: () => command<string | null>("labs_flash_vulkan_report"),
  download: () => command<void>("labs_flash_vulkan_download"),
  cancelDownload: (selection: ModelSelection) => command<void>("cancel_model_download", { selection }),
};

// `null` means that this build does not offer the feature. Model changes refresh everything below "models".
export const flashVulkanQuery = () => queryOptions({ queryKey: ["models", "labs-flash-vulkan"], queryFn: flashVulkanApi.status });
// Library changes refresh everything below "song", so the report appears as soon as a run ends. The download refreshes it too.
export const flashVulkanReportQuery = () => queryOptions({ queryKey: ["song", "labs-flash-vulkan-report"], queryFn: flashVulkanApi.report });
