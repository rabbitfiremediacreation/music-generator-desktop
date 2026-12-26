import { queryOptions, useMutation, useQueryClient } from "@tanstack/react-query";
import { trainingApi } from "./api";

const all = ["training"] as const;
export const datasetsQuery = () => queryOptions({ queryKey: [...all, "datasets"], queryFn: trainingApi.datasets });
export const datasetQuery = (id: string) => queryOptions({ queryKey: [...all, "dataset", id], queryFn: () => trainingApi.dataset(id) });
/** The audio of a recording never changes, so edits do not load it again. */
export const recordingAudioQuery = (id: string) =>
  queryOptions({ queryKey: ["training-audio", id], queryFn: () => trainingApi.recordingAudio(id) });

/** Load the shown dataset and the list again, because the backend decides what is still missing. */
export function useTrainingRefresh() {
  const client = useQueryClient();
  return () => client.invalidateQueries({ queryKey: all });
}

/** A change that counts as finished once the interface shows its result. */
export function useTrainingChange<Value = void>(change: (value: Value) => Promise<unknown>) {
  const refresh = useTrainingRefresh();
  return useMutation({ mutationFn: change, onSuccess: refresh });
}
