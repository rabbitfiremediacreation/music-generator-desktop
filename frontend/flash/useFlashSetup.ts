import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { invalidateModels } from "../react/models/model-state";
import { flashApi, flashProgressKey, flashStatusQuery, flashTermsQuery } from "./api";

export const flashSetupKey = ["models", "flash-setup"] as const;

/** Consent and runtime setup in one step. `accepted` carries the hash of the license the user just agreed to. */
export function useFlashSetup({ enabled = true, withRuntime = true, onReady }: { enabled?: boolean; withRuntime?: boolean; onReady?: () => void } = {}) {
  const client = useQueryClient();
  const terms = useQuery({ ...flashTermsQuery(), enabled });
  const status = useQuery({ ...flashStatusQuery(), enabled });
  const setup = useMutation({
    mutationKey: flashSetupKey,
    mutationFn: async ({ accepted, repair = false }: { accepted?: string; repair?: boolean }) => {
      if (accepted) await flashApi.acceptTerms(accepted);
      if (repair || (withRuntime && !status.data?.installed)) await flashApi.installRuntime(repair);
    },
    onMutate: () => { client.setQueryData(flashProgressKey, null); },
    onSuccess: onReady,
    onSettled: () => invalidateModels(client),
  });
  return { terms, status, setup };
}
