import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { backend } from "../../backend";
import type { HuggingFacePin, ModelSelection } from "../../types";
import { invalidateModels, useTitleModelDownload } from "./model-state";
import { hasModelEngine, needsEngine } from "../../model-options";

export function useModelDialog(selection: ModelSelection | null, selectionRevision: number, onUse: (selection: ModelSelection, before: number) => void) {
  const client = useQueryClient();
  const catalog = useQuery({ queryKey: ["models", "catalog"], queryFn: backend.modelCatalog, networkMode: "always", retry: false, staleTime: 0 });
  const discovery = useQuery({
    queryKey: ["hugging-face-models"], queryFn: backend.discoverHuggingFaceModels, enabled: catalog.isSuccess,
    networkMode: "always", retry: false, staleTime: 5 * 60 * 1000, refetchOnWindowFocus: false,
  });
  const settings = useQuery({ queryKey: ["settings"], queryFn: backend.settings, networkMode: "always", retry: false });
  const [draft, setDraft] = useState(selection), [message, setMessage] = useState("");
  const snapshot = catalog.data;
  const requested = draft ?? snapshot?.selection;
  const visible = !snapshot || !requested || hasModelEngine(snapshot, requested) || needsEngine(snapshot, requested) ? requested :
    snapshot.recommended_profiles.find(item => hasModelEngine(snapshot, item) || needsEngine(snapshot, item)) ??
    snapshot.profiles?.find(item => item.engine_installed !== false)?.selection ??
    (snapshot.ace_step_available ? snapshot.model_profiles?.["ace-step"] : undefined);
  const invalidate = () => invalidateModels(client);
  const install = useMutation({
    mutationKey: ["models", "install"], networkMode: "always",
    mutationFn: async ({ next, verifyOnly }: { next: ModelSelection; before: number; verifyOnly: boolean }) => {
      if (verifyOnly) {
        await backend.verifyImportedModels(next);
        return null;
      }
      return backend.useModels(next);
    },
    onMutate: () => setMessage(""),
    onSuccess: async (selected, { before }) => {
      if (selected) onUse(selected, before);
      setMessage(selected ? "picker_selected" : "provider_import_verified");
      await invalidate();
    },
    onError: invalidate,
  });
  const title = useTitleModelDownload(setMessage);
  const cancel = useMutation({
    mutationFn: () => {
      if (title.isPending) return backend.cancelTransfer("models", "title");
      if (install.variables && !install.variables.verifyOnly) return backend.cancelProfileTransfer("models", install.variables.next);
      return backend.cancelModelDownload();
    },
    networkMode: "always",
  });
  const adopt = useMutation({
    mutationKey: ["models", "hugging-face-adopt"], networkMode: "always",
    mutationFn: ({ pin, draft }: { pin: HuggingFacePin; draft: ModelSelection }) => backend.adoptHuggingFaceModel(pin, draft),
    onSuccess: async (selected) => {
      await invalidate();
      setMessage("");
      setDraft(selected);
    },
  });
  const busy = install.isPending || title.isPending || adopt.isPending;
  function apply(verifyOnly: boolean) {
    const next = visible;
    if (next && !busy) install.mutate({ next, before: selectionRevision, verifyOnly });
  }
  return { catalog, discovery, settings, draft: visible, setDraft, busy, install, title, cancel, adopt, apply, message, setMessage };
}
