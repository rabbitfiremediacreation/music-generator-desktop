import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { backend } from "../backend";
import { invalidateModels } from "../react/models/model-state";
import type { DownloadProgress } from "../types";
import { overallProgress, trackDownload, type Downloads } from "./download-progress";
import type { EasyModel } from "./models";

const engineProgressKey = ["engines", "progress"] as const;

/** Install the engine if it is missing, then download, verify and activate the model. */
export function useEasyInstall() {
  const client = useQueryClient();
  const [step, setStep] = useState<"engine" | "model">("model");
  const [files, setFiles] = useState<Downloads>({});
  const engineProgress = useQuery<DownloadProgress | null>({ queryKey: engineProgressKey, queryFn: async () => null, enabled: false }).data;
  useEffect(() => {
    const subscription = listen<DownloadProgress | null>("model-download-progress", ({ payload }) => {
      if (payload) setFiles(current => trackDownload(current, payload));
    });
    return () => { void subscription.then(stop => stop(), () => {}); };
  }, []);
  const install = useMutation({
    mutationKey: ["models", "easy-install"],
    mutationFn: async ({ engine, selection }: EasyModel) => {
      if (engine) {
        if (!engine.id) throw new Error("engine_package_unavailable");
        client.setQueryData(engineProgressKey, null);
        setStep("engine");
        await backend.installEngine({ id: engine.id });
      }
      setFiles({});
      setStep("model");
      await backend.useModels(selection);
    },
    onSettled: () => Promise.all([client.invalidateQueries({ queryKey: ["engines"] }), invalidateModels(client)]),
  });
  const cancel = useMutation({
    mutationFn: async () => {
      const model = install.variables;
      if (!model) return;
      if (step === "engine" && model.engine?.id) await backend.cancelTransfer("engines", model.engine.id);
      else await backend.cancelProfileTransfer("models", model.selection);
    },
  });
  const progress = step === "engine" ? engineProgress : overallProgress(files, install.variables?.modelBytes ?? 0);
  return { install, cancel, step, progress };
}
