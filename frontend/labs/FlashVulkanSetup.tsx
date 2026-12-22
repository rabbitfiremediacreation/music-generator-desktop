import { useState } from "react";
import { useIsMutating, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { flashApi, flashTermsQuery } from "../flash/api";
import { FlashTermsDialog } from "../flash/FlashTermsDialog";
import { formatBytes } from "../flash/format";
import { useI18n } from "../react/i18n";
import { ModelDownloadProgress } from "../react/models/ModelDownloadProgress";
import { invalidateModels } from "../react/models/model-state";
import { flashVulkanApi, flashVulkanReportQuery, type FlashVulkanStatus } from "./api";
import { flashVulkanText } from "./messages";

const downloadKey = ["models", "labs-flash-vulkan"] as const;

/** License first, then the weights. Each step waits for its own click. A download goes on while the window is closed. */
export function FlashVulkanSetup({ status }: { status: FlashVulkanStatus }) {
  const { t, language } = useI18n();
  const text = flashVulkanText(language);
  if (status.unavailable_reason === "flash_consent_required") return <License />;
  if (status.unavailable_reason === "engine_install_required") return <p className="setup-error" role="status">{text.engine_missing}</p>;
  if (status.unavailable_reason) return <p className="setup-error" role="status">{modelErrorText(status.unavailable_reason, t)}</p>;
  return <Weights status={status} />;
}

function License() {
  const { t, language } = useI18n();
  const text = flashVulkanText(language);
  const client = useQueryClient();
  const [reviewing, setReviewing] = useState(false);
  const terms = useQuery(flashTermsQuery());
  const accept = useMutation({ mutationFn: flashApi.acceptTerms, onSettled: () => invalidateModels(client) });
  const failure = terms.error ?? accept.error;
  return <section className="labs-step">
    <p>{text.license_needed}</p>
    <button type="button" className="aktion" disabled={!terms.data || accept.isPending} onClick={() => setReviewing(true)}>{text.license_review}</button>
    {failure && <p className="setup-error" role="alert">{modelErrorText(failure, t)}</p>}
    {reviewing && terms.data && <FlashTermsDialog terms={terms.data} onClose={() => setReviewing(false)}
      onAccept={sha256 => { setReviewing(false); accept.mutate(sha256); }} />}
  </section>;
}

function Weights({ status }: { status: FlashVulkanStatus }) {
  const { t, language } = useI18n();
  const text = flashVulkanText(language);
  const client = useQueryClient();
  const download = useMutation({
    mutationKey: downloadKey, mutationFn: flashVulkanApi.download, networkMode: "always",
    onMutate: () => { client.setQueryData(["models", "progress"], null); },
    onSettled: () => Promise.all([invalidateModels(client), client.invalidateQueries({ queryKey: flashVulkanReportQuery().queryKey })]),
  });
  const busy = useIsMutating({ mutationKey: downloadKey }) > 0;
  const missing = status.missing_bytes > 0;
  const spaceLow = status.free_bytes !== null && status.missing_bytes > status.free_bytes;
  const cancelled = download.error?.message === "Operation cancelled";
  return <section className="labs-step">
    <p>{missing ? text.model_missing(formatBytes(status.missing_bytes, language)) : text.model_unchecked}</p>
    {spaceLow && <p className="setup-error" role="status">{text.space_low}</p>}
    {busy
      ? <button type="button" className="sek" onClick={() => void flashVulkanApi.cancelDownload(status.selection)}>{text.cancel}</button>
      : <button type="button" className="aktion" disabled={spaceLow} onClick={() => download.mutate()}>{missing ? text.download : text.check}</button>}
    <ModelDownloadProgress busy={busy} />
    {download.error && !cancelled && <p className="setup-error" role="alert">{modelErrorText(download.error, t)}</p>}
  </section>;
}
