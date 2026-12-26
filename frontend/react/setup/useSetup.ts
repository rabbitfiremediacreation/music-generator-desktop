import { useEffect, useRef, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import catalog from "../../../models/catalog.json";
import { generationPolicyQuery } from "../data";
import { useCudaSetup } from "./useCudaSetup";
import { backend } from "../../backend";
import { modelLabel } from "../../expert-mode";
import { selectionFromSettings } from "../../creator-models";
import type { Bootstrap, DownloadProgress, SetupRequest } from "../../types";

/** Setup keeps editable paths separate from debounced estimates and durable settings. */
export function useSetup(bootstrap: Bootstrap, onReady?: () => void) {
  const client = useQueryClient();
  const aceRecommendations = bootstrap.recommended_profiles.filter(profile => profile.provider === "ace-step");
  const canUseXl = bootstrap.settings.expert_mode || aceRecommendations.some(profile => profile.synthesis.includes("-xl-"));
  const [draft, setDraft] = useState<SetupRequest>(() => ({
    models_dir: bootstrap.settings.models_dir, songs_dir: bootstrap.settings.songs_dir,
    xl: canUseXl && selectionFromSettings(bootstrap.settings).synthesis.includes("-xl-"),
    lm: bootstrap.settings.lm_model.match(/-(0\.6B|1\.7B|4B)-/)?.[1] || bootstrap.hardware.recommended_lm,
  }));
  const recommended = aceRecommendations.find(profile => profile.synthesis.includes("-xl-") === draft.xl);
  const lm = bootstrap.settings.expert_mode ? draft.lm : recommended ? modelLabel(recommended.language, false) : bootstrap.hardware.recommended_lm;
  const request = { ...draft, lm, models_dir: draft.models_dir.trim(), songs_dir: draft.songs_dir.trim() };
  const [paths, setPaths] = useState(() => ({ models_dir: request.models_dir, songs_dir: request.songs_dir }));
  useEffect(() => {
    const timer = setTimeout(() => setPaths({ models_dir: draft.models_dir.trim(), songs_dir: draft.songs_dir.trim() }), 300);
    return () => clearTimeout(timer);
  }, [draft.models_dir, draft.songs_dir]);
  const debouncing = paths.models_dir !== request.models_dir || paths.songs_dir !== request.songs_dir;
  const unsupported = !bootstrap.settings.expert_mode && !aceRecommendations.length;
  const estimate = useQuery({ queryKey: ["setup-estimate", { ...request, ...paths }], queryFn: () => backend.estimate({ ...request, ...paths }), networkMode: "always", enabled: !unsupported, retry: false });
  const [standard, xl] = catalog.basic_models.synthesis;
  const starter = {
    provider: "ace-step",
    synthesis: request.xl ? xl : standard,
    language: bootstrap.manifest.models.find(model => model.kind === request.lm)?.file ?? "",
  };
  const policy = useQuery({ ...generationPolicyQuery(starter), networkMode: "always", retry: false });
  const progress = useQuery<DownloadProgress | null>({ queryKey: ["setup", "progress"], queryFn: async () => null, enabled: false, networkMode: "always" }).data;
  const stage = useQuery<string | null>({ queryKey: ["setup", "stage"], queryFn: async () => null, enabled: false, networkMode: "always" }).data;
  const setup = useMutation({
    mutationKey: ["setup"], networkMode: "always",
    mutationFn: ({ request, foldersOnly = false }: { request: SetupRequest; foldersOnly?: boolean }) =>
      foldersOnly ? backend.setupLibrary(request) : backend.setup(request),
    onMutate: () => { cancel.reset(); client.setQueryData(["setup", "stage"], null); },
    onSuccess: async () => {
      client.setQueryData<Bootstrap>(["bootstrap"], old => old ? { ...old, needs_setup: false, settings: { ...old.settings, setup_complete: true } } : old);
      // The setup may have installed the engine that the CUDA check needs, so the next visit checks again.
      void client.invalidateQueries({ queryKey: ["cuda", "status"], refetchType: "none" });
      await Promise.all(["settings", "models", "generation-policy", "songs", "folders", "queue", "health"].map(key => client.invalidateQueries({ queryKey: [key] })));
    },
    onSettled: () => client.invalidateQueries({ queryKey: ["setup-estimate"] }),
  });
  const cancel = useMutation({ mutationFn: backend.cancelSetup, networkMode: "always" });
  const cuda = useCudaSetup(bootstrap.hardware, starter, () => { cancel.reset(); setup.reset(); });
  const initialized = useRef(false);
  useEffect(() => {
    if (!initialized.current && (!estimate.isPending || unsupported) && !policy.isPending && (!cuda.enabled || !cuda.status.isPending)) { initialized.current = true; onReady?.(); }
  }, [estimate.isPending, policy.isPending, unsupported, onReady, cuda.enabled, cuda.status.isPending]);
  return { draft, setDraft, request, canUseXl, unsupported, debouncing, estimate, policy, progress, stage, setup, cancel, cuda };
}
