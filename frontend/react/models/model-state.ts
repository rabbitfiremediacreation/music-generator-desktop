import { useMutation, useQueryClient, type QueryClient } from "@tanstack/react-query";
import { backend } from "../../backend";
import type { ModelTarget } from "../../types";

/** Model configuration changes refresh both choices, their observed execution policy and what a training can use. */
export async function invalidateModels(client: QueryClient) {
  await Promise.all(["settings", "models", "generation-policy", "health", "queue", "training"].map(key => client.invalidateQueries({ queryKey: [key] })));
}

export function useTitleModelDownload(setMessage?: (message: string) => void) {
  const client = useQueryClient();
  return useMutation({
    mutationKey: ["models", "title-download"], mutationFn: backend.downloadTitleModel, networkMode: "always",
    onMutate: () => setMessage?.(""),
    onSuccess: async () => { setMessage?.("picker_selected"); await invalidateModels(client); },
    onError: () => invalidateModels(client),
  });
}

/** Check the files of an installed model. The backend neither downloads nor activates anything. */
export function useModelVerification() {
  const client = useQueryClient();
  return useMutation({
    mutationKey: ["models", "verify"], networkMode: "always", retry: false,
    mutationFn: (target: ModelTarget) => backend.verifyInstalledModel(target),
    onSettled: () => invalidateModels(client),
  });
}
