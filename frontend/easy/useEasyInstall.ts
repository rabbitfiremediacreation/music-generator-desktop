import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { backend } from "../backend";
import { invalidateModels } from "../react/models/model-state";
import type { DownloadProgress, ModelSelection } from "../types";
import { cancelCuda, installCuda, useCudaProgress } from "./cuda-install";
import { overallProgress, trackDownload, type Downloads } from "./download-progress";
import type { EasyModel } from "./models";

export const easyInstallKey = ["models", "easy-install"] as const;
const engineProgressKey = ["engines", "progress"] as const;

export type InstallStep = "engine" | "cuda" | "model";
export type InstallPlan = EasyModel & { cuda?: boolean };

/**
 * Install the engine if it is missing, then download, verify and activate the model.
 * Models the user has to import get only their engine.
 * The optional CUDA runtime comes in between. The model follows even if it fails or is skipped.
 */
export function useEasyInstall(onReady?: (selection: ModelSelection) => void) {
  const client = useQueryClient();
  const [step, setStep] = useState<InstallStep>("model");
  const [files, setFiles] = useState<Downloads>({});
  const engineProgress = useQuery<DownloadProgress | null>({ queryKey: engineProgressKey, queryFn: async () => null, enabled: false }).data;
  const cudaProgress = useCudaProgress();
  useEffect(() => {
    const subscription = listen<DownloadProgress | null>("model-download-progress", ({ payload }) => {
      if (payload) setFiles(current => trackDownload(current, payload));
    });
    return () => { void subscription.then(stop => stop(), () => {}); };
  }, []);
  const install = useMutation({
    mutationKey: easyInstallKey,
    mutationFn: async ({ engine, selection, metadata, cuda }: InstallPlan) => {
      if (engine) {
        if (!engine.id) throw new Error("engine_package_unavailable");
        client.setQueryData(engineProgressKey, null);
        setStep("engine");
        await backend.installEngine({ id: engine.id });
        if (metadata?.acquisition === "manual") return;
      }
      if (cuda) {
        setStep("cuda");
        await installCuda(client).catch(() => {});
      }
      setFiles({});
      setStep("model");
      const selected = await backend.useModels(selection);
      onReady?.(selected);
    },
    onSettled: () => Promise.all([client.invalidateQueries({ queryKey: ["engines"] }), invalidateModels(client)]),
  });
  const cancel = useMutation({
    mutationFn: async () => {
      const model = install.variables;
      if (!model) return;
      if (step === "engine" && model.engine?.id) await backend.cancelTransfer("engines", model.engine.id);
      else if (step === "cuda") await cancelCuda();
      else await backend.cancelProfileTransfer("models", model.selection);
    },
  });
  const progress = step === "engine" ? engineProgress : step === "cuda" ? cudaProgress : overallProgress(files, install.variables?.modelBytes ?? 0);
  return { install, cancel, step, progress };
}
