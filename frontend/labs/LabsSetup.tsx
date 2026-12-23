import { useState } from "react";
import { useMutation, useMutationState, useQuery, useQueryClient } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { flashApi, flashTermsQuery } from "../flash/api";
import { FlashTermsDialog } from "../flash/FlashTermsDialog";
import { formatBytes } from "../flash/format";
import { useI18n } from "../react/i18n";
import { ModelDownloadProgress } from "../react/models/ModelDownloadProgress";
import { invalidateModels } from "../react/models/model-state";
import { labsApi, labsReportQuery, type LabsEngine, type LabsStatus, type LabsVariant } from "./api";
import { labsText } from "./messages";

interface Setup { engine: LabsEngine; variant: LabsVariant; status: LabsStatus }

/** License first, then the weights. Each step waits for its own click. A download goes on while the window is closed. */
export function LabsSetup(setup: Setup) {
  const { engine, status } = setup;
  const { t, language } = useI18n();
  const text = labsText(engine, language);
  if (status.unavailable_reason === "flash_consent_required") return <License engine={engine} />;
  if (status.unavailable_reason === "engine_install_required") return <p className="setup-error" role="status">{text.engine_missing}</p>;
  if (status.unavailable_reason) return <p className="setup-error" role="status">{modelErrorText(status.unavailable_reason, t)}</p>;
  return <Weights {...setup} />;
}

function License({ engine }: { engine: LabsEngine }) {
  const { t, language } = useI18n();
  const text = labsText(engine, language);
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

/** Finds a running download again after the window was closed, also one of other weights of the same engine. */
function Weights({ engine, variant, status }: Setup) {
  const { t, language } = useI18n();
  const text = labsText(engine, language);
  const client = useQueryClient();
  const mutationKey = ["models", engine, "download"];
  const download = useMutation({
    mutationKey, mutationFn: (_: LabsStatus["selection"]) => labsApi.download(engine, variant), networkMode: "always",
    onMutate: () => { client.setQueryData(["models", "progress"], null); },
    onSettled: () => Promise.all([invalidateModels(client), client.invalidateQueries({ queryKey: labsReportQuery(engine).queryKey })]),
  });
  const [running] = useMutationState({ filters: { mutationKey, status: "pending" }, select: ({ state }) => state.variables as LabsStatus["selection"] });
  const missing = status.missing_bytes > 0;
  const spaceLow = status.free_bytes !== null && status.missing_bytes > status.free_bytes;
  const cancelled = download.error?.message === "Operation cancelled";
  return <section className="labs-step">
    <p>{missing ? text.model_missing(formatBytes(status.missing_bytes, language)) : text.model_unchecked}</p>
    {spaceLow && <p className="setup-error" role="status">{text.space_low}</p>}
    {running
      ? <button type="button" className="sek" onClick={() => void labsApi.cancelDownload(running)}>{text.cancel}</button>
      : <button type="button" className="aktion" disabled={spaceLow} onClick={() => download.mutate(status.selection)}>{missing ? text.download : text.check}</button>}
    <ModelDownloadProgress busy={Boolean(running)} />
    {download.error && !cancelled && <p className="setup-error" role="alert">{modelErrorText(download.error, t)}</p>}
  </section>;
}
