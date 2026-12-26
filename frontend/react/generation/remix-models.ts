import type { ModelSelection, Settings } from "../../types";
import { useProviderModels } from "./provider-models";

/** Remix submits an eligible model with each job, independently of the Create default. */
export function useRemixModels(active: boolean, choice: ModelSelection | undefined, creation: ModelSelection | null, settings: Settings) {
  return useProviderModels("ace-step", active, [choice, creation], settings);
}
