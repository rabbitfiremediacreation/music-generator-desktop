import { useRef } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { backend } from "../../backend";
import type { Bootstrap, CudaStatus, DownloadProgress, ModelSelection } from "../../types";
import { queryKeys } from "../data";
import { cudaStatusQuery, supportsCuda } from "./cuda-status";

/** Checks CUDA and installs its runtime on request. Only an installation changes the disk and therefore the space estimate. */
export function useCudaSetup(hardware: Bootstrap["hardware"], starter: ModelSelection, resetFeedback: () => void) {
  const client = useQueryClient();
  const enabled = supportsCuda(hardware);
  const query = cudaStatusQuery(hardware), key = query.queryKey;
  const status = useQuery(query);
  const progress = useQuery<DownloadProgress | null>({ queryKey: ["cuda", "progress"], queryFn: async () => null, enabled: false }).data;
  const stage = useQuery<string | null>({ queryKey: ["cuda", "stage"], queryFn: async () => null, enabled: false }).data;
  const locked = useRef(false);
  const operation = useMutation({
    mutationKey: ["setup", "cuda"], networkMode: "always", retry: false,
    mutationFn: async (install: boolean) => {
      await client.cancelQueries({ queryKey: key });
      return install ? backend.installCuda() : backend.cudaStatus();
    },
    onError: (error, install) => { if (!install) client.setQueryData<CudaStatus>(key, { state: "check_failed", download_bytes: 0, details: error.message }); },
    onSuccess: (value: CudaStatus) => { client.setQueryData(key, value); },
    onSettled: async (_data, error, install) => {
      if (error && install) await client.refetchQueries({ queryKey: key });
      await client.fetchQuery({ queryKey: queryKeys.policy(starter), queryFn: () => backend.generationPolicy(starter, true), staleTime: 0 }).catch(() => {});
      await Promise.all(["generation-policy", "health", "models", ...(install ? ["setup-estimate"] : [])].map(domain => client.invalidateQueries({ queryKey: [domain] })));
      locked.current = false;
    },
  });
  const run = (install: boolean) => {
    if (locked.current || !enabled || status.isFetching) return;
    if (install && status.data?.state !== "runtime_missing") return;
    locked.current = true;
    resetFeedback();
    client.setQueryData(["cuda", "progress"], null);
    client.setQueryData(["cuda", "stage"], null);
    operation.mutate(install);
  };
  return { enabled, status, operation, run, progress, stage };
}
