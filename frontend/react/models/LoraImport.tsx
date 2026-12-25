import { useMutation, useQueryClient } from "@tanstack/react-query";
import { backend } from "../../backend";
import { modelErrorText } from "../../expert-mode";
import type { LoraAdapter } from "../../types";
import { useI18n } from "../i18n";
import { loraBase, loraName } from "./lora-labels";
import { invalidateModels } from "./model-state";
import "./lora-import.css";

/** Adds the user's own files. The app finds out which model they belong to, and says so if it is not one of these. */
export function LoraImport({ belongs, disabled }: { belongs: (adapter: LoraAdapter) => boolean; disabled: boolean }) {
  const { t } = useI18n(), client = useQueryClient();
  const add = useMutation({
    mutationFn: (folder: boolean) => backend.importLora(t(folder ? "lora_own_folder" : "lora_own_file"), folder),
    networkMode: "always", onSettled: () => invalidateModels(client),
  });
  const busy = disabled || add.isPending;
  return <>
    <div className="lora-import">
      <button type="button" className="sek" disabled={busy} onClick={() => add.mutate(false)}>{t("lora_own_file")}</button>
      <button type="button" className="sek" disabled={busy} onClick={() => add.mutate(true)}>{t("lora_own_folder")}</button>
    </div>
    {add.data && !belongs(add.data) && <p className="small" role="status">{t("lora_own_added", loraName(add.data), loraBase(add.data))}</p>}
    {add.error && <p className="setup-error" role="alert">{modelErrorText(add.error, t)}</p>}
  </>;
}
