import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { backend } from "../backend";
import { invalidateModels } from "../react/models/model-state";
import type { DownloadProgress } from "../types";
import type { EasyModel } from "./models";

const progressKeys = { engine: ["engines", "progress"], model: ["models", "progress"] } as const;

/** Install the engine if it is missing, then download, verify and activate the model. */
export function useEasyInstall() {
  const client = useQueryClient();
  const [step, setStep] = useState<"engine" | "model">("model");
  const progress = useQuery<DownloadProgress | null>({ queryKey: progressKeys[step], queryFn: async () => null, enabled: false }).data;
  const install = useMutation({
    mutationKey: ["models", "easy-install"],
    mutationFn: async ({ engine, selection }: EasyModel) => {
      if (engine) {
        if (!engine.id) throw new Error("engine_package_unavailable");
        client.setQueryData(progressKeys.engine, null);
        setStep("engine");
        await backend.installEngine({ id: engine.id });
      }
      client.setQueryData(progressKeys.model, null);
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
  return { install, cancel, step, progress };
}
