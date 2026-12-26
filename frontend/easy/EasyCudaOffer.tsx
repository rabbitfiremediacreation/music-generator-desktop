import { useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { formatBytes } from "../flash/format";
import { useI18n } from "../react/i18n";
import { readPreference, storePreference } from "../react/preferences";
import { cudaDiagnostics, cudaMessage } from "../react/setup/cuda-hint";
import type { Bootstrap } from "../types";
import { cancelCuda, cudaInstallKey, installCuda, useCudaProgress, useMissingCuda } from "./cuda-install";
import { EasyInstallProgress } from "./EasyInstallProgress";
import type { EasyModel } from "./models";

const storageKey = "easy_cuda_offer";

/** Offers the missing CUDA runtime once the model is ready. Songs keep running, the installation waits for the current one. */
export function EasyCudaOffer({ model, hardware, disabled }: { model: EasyModel; hardware: Bootstrap["hardware"]; disabled: boolean }) {
  const { t, language } = useI18n();
  const client = useQueryClient();
  const [hidden, setHidden] = useState(() => readPreference(storageKey, "") === "hidden");
  const missing = useMissingCuda(model, hardware);
  const progress = useCudaProgress();
  const install = useMutation({ mutationKey: cudaInstallKey, mutationFn: () => installCuda(client) });
  const cancel = useMutation({ mutationFn: cancelCuda });
  const cancelled = install.error?.message === "Operation cancelled";
  const failure = cancelled ? undefined : install.error;
  const problem = install.data && install.data.state !== "ready" ? install.data : undefined;
  function hide() {
    setHidden(true);
    storePreference(storageKey, "hidden");
  }
  if (install.isPending) return <EasyInstallProgress step="cuda" progress={progress} cancelling={cancel.isPending} onCancel={() => cancel.mutate()} />;
  if (hidden || !model.ready || !(missing || problem)) return null;
  return <section className="easy-install easy-cuda" aria-label={t("cuda_download")}>
    {missing && <p>{t("easy_cuda_offer")}</p>}
    {missing && <p className="small">{t("cuda_download_info")} {formatBytes(missing.download_bytes, language)}</p>}
    {cancelled && <p className="small" role="status">{t("cuda_cancelled")}</p>}
    {(failure || problem) && <p className="setup-error" role="alert">{t(problem ? `cuda_${cudaMessage(problem, hardware)}` : "cuda_download_failed")}</p>}
    {(failure || problem?.details) && <details><summary>{t("cuda_details")}</summary>
      <pre className="whitespace-pre-wrap wrap-anywhere text-xs">{cudaDiagnostics([failure, problem?.details], hardware, t)}</pre></details>}
    <div className="easy-cuda-actions">
      {missing && <button type="button" className="sek" disabled={disabled} onClick={() => install.mutate()}>{t("cuda_download")}</button>}
      <button type="button" className="easy-terms" onClick={hide}>{t("easy_cuda_hide")}</button>
    </div>
  </section>;
}
