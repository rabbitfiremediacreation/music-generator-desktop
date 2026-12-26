import { queryOptions, useMutation, useQueryClient } from "@tanstack/react-query";
import { queryKeys } from "../../react/data";
import { jobsApi } from "./api";
import type { Options } from "./types";

/** The backend announces changes of a running job, so its event only has to reload these queries. */
export const jobsKey = "training-jobs";
export const jobsQuery = (dataset: string) => queryOptions({ queryKey: [jobsKey, dataset], queryFn: () => jobsApi.list(dataset) });
/** Both depend on the clips and share the first key with the dataset, so its edits ask again. */
export const trainersQuery = (dataset: string) =>
  queryOptions({ queryKey: ["training", "trainers", dataset], queryFn: () => jobsApi.trainers(dataset) });
export const checkQuery = (dataset: string, trainer: string, options: Options) => queryOptions({
  queryKey: ["training", "check", dataset, trainer, options], queryFn: () => jobsApi.check(dataset, trainer, options), staleTime: 0,
});

/** A change to a job that counts as finished once the interface shows its result. */
export function useJobChange<Value = void>(change: (value: Value) => Promise<unknown>) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: change,
    onSettled: () => Promise.all([jobsKey, queryKeys.queue[0]].map(key => client.invalidateQueries({ queryKey: [key] }))),
  });
}
