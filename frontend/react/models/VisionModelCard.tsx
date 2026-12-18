import { useIsMutating, useMutation, useQueryClient } from "@tanstack/react-query";
import { useId } from "react";
import { backend } from "../../backend";
import { modelErrorText } from "../../expert-mode";
import type { ModelCatalog } from "../../types";
import { useI18n } from "../i18n";
import { ModelDownloadProgress } from "./ModelDownloadProgress";
import { invalidateModels } from "./model-state";

const installKey = ["models", "vision-download"] as const;

export function VisionModelCard({ catalog, disabled }: { catalog: ModelCatalog; disabled?: boolean }) {
  const { t, language } = useI18n();
  const heading = useId();
  const client = useQueryClient();
  const busy = useIsMutating({ mutationKey: ["models"] }) > 0;
  const downloading = useIsMutating({ mutationKey: installKey }) > 0;
  const install = useMutation({
    mutationKey: installKey, mutationFn: backend.downloadVisionModel, networkMode: "always", retry: false,
    onMutate: () => { client.setQueryData(["models", "vision-progress"], null); },
    onSettled: () => invalidateModels(client),
  });
  const disable = useMutation({
    mutationKey: ["models", "vision-disable"], mutationFn: backend.disableVisionModel,
    networkMode: "always", onSettled: () => invalidateModels(client),
  });
  const cancel = useMutation({ mutationFn: () => backend.cancelTransfer("models", "vision"), networkMode: "always" });
  const model = catalog.vision_model;
  if (!model) return null;
  const bytes = new Intl.NumberFormat(language, { maximumFractionDigits: 2 });
  const spaceLow = model.download_bytes > 0 && catalog.free_bytes !== null &&
    model.download_bytes + 64 * 1024 ** 2 > catalog.free_bytes;
  const error = cancel.error ?? disable.error ?? install.error;
  const action = model.verified ? "vision_enable" : model.download_bytes ? "vision_install" : "vision_verify";

  return <section className="title-model-card" aria-labelledby={heading}>
    <h3 id={heading}>{t("vision_model")} · Qwen3-VL 2B</h3>
    <p className="small">{t("vision_opt_in")}</p>
    <p className="small" role="status">{bytes.format(model.estimated_bytes / 1e9)} GB · {t(model.enabled ? "browser_active" : model.verified ? "picker_installed" : "picker_missing")}
      {model.present && model.download_bytes > 0 && ` · ${t("picker_download")} ${bytes.format(model.download_bytes / 1e9)} GB`}
    </p>
    {!model.runtime_available && <p className="setup-error">{t("vision_runtime_missing")}</p>}
    {spaceLow && <p className="setup-error">{t("browser_space_low")}</p>}
    {downloading ? <div className="installed-models-progress">
      <ModelDownloadProgress busy source="vision-progress" />
      <button type="button" className="sek" disabled={cancel.isPending} onClick={() => cancel.mutate()}>{t("picker_cancel_download")}</button>
    </div> : model.enabled ?
      <button type="button" className="sek" disabled={disabled || busy} onClick={() => disable.mutate()}>{t("vision_disable")}</button> :
      <button type="button" className="sek" disabled={disabled || busy || spaceLow || !model.runtime_available}
        onClick={() => { cancel.reset(); disable.reset(); install.mutate(); }}>{t(action)}</button>}
    {error && error.message !== "Operation cancelled" && <p role="alert" className="setup-error">{modelErrorText(error, t)}</p>}
  </section>;
}
