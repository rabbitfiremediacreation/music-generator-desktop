import { useState } from "react";
import type { Bootstrap, GenerationPolicy } from "../../types";
import { useI18n } from "../i18n";
import { cudaDiagnostics, cudaMessage } from "./cuda-hint";
import { CudaDriverHelp } from "./CudaDriverHelp";
import type { useCudaSetup } from "./useCudaSetup";

interface Props {
  state: ReturnType<typeof useCudaSetup>;
  hardware: Bootstrap["hardware"];
  policy?: GenerationPolicy;
  disabled: boolean;
}

export function CudaSetup({ state, hardware, policy, disabled }: Props) {
  const { t, language } = useI18n();
  const [linkError, setLinkError] = useState<unknown>();
  if (!state.enabled) return null;
  const { status, operation } = state;
  const failure = operation.error;
  const cancelled = failure?.message === "Operation cancelled";
  const working = operation.isPending || status.isFetching;
  const message = working ? operation.isPending && operation.variables ? "downloading" : "checking" : cancelled ? "cancelled" : failure ? operation.variables ? "download_failed" : "check_failed" : status.error ? "check_failed" : status.data ? cudaMessage(status.data, hardware, policy) : "checking";
  const reasons = [linkError, failure || status.error || status.data?.details];
  const driverProblem = message === "driver_missing" || message === "start_failed";
  return <section id="cudaSetup" className="hardware-card" aria-busy={working}>
    <p role="status" aria-live="polite">{t(`cuda_${message}`)}</p>
    {status.data?.state === "runtime_missing" && <>
      <p className="small">{t("cuda_download_info")} {new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(status.data.download_bytes / 1024 ** 3)} GiB</p>
      <button type="button" className="aktion" disabled={disabled || working} onClick={() => state.run(true)}>{t("cuda_download")}</button>
    </>}
    <button type="button" className="sek" disabled={disabled || working} onClick={() => state.run(false)}>{t("cuda_recheck")}</button>
    {driverProblem && <CudaDriverHelp missing={message === "driver_missing"} hardware={hardware} policy={policy} onLinkError={setLinkError} />}
    {(driverProblem || reasons.some(Boolean)) && <details><summary>{t("cuda_details")}</summary><pre className="whitespace-pre-wrap wrap-anywhere text-xs">{cudaDiagnostics(reasons, hardware, t)}</pre></details>}
  </section>;
}
