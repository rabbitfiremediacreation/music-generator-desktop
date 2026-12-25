import { useMutation, useQueryClient } from "@tanstack/react-query";
import { backend } from "../../backend";
import { ModelDownloadProgress } from "../../react/models/ModelDownloadProgress";
import { invalidateModels } from "../../react/models/model-state";
import { useI18n } from "../../react/i18n";
import { ErrorState } from "../../react/ui";
import { jobsApi } from "./api";
import { useSizes } from "./format";

/** Gets the weights a trainer still needs. Without `bytes` the files are there and only need their check. */
export function WeightsDownload({ trainer, bytes }: { trainer: string; bytes: number }) {
  const { t } = useI18n(), { disk } = useSizes(), client = useQueryClient();
  const download = useMutation<void, string>({
    mutationKey: ["models", "training-weights"], networkMode: "always", retry: false,
    mutationFn: () => jobsApi.downloadWeights(trainer),
    onSettled: () => Promise.all([invalidateModels(client), client.invalidateQueries({ queryKey: ["training", "check"] })]),
  });
  const cancel = useMutation({ mutationFn: () => backend.cancelTransfer("models", trainer), networkMode: "always" });
  const label = bytes ? t("training_weights_download", disk(bytes)) : t("model_verify");
  const error = download.error === "Operation cancelled" ? null : download.error;
  return <div className="training-weights">
    {download.isPending
      ? <><ModelDownloadProgress busy label={label} />
        <button type="button" className="sek" disabled={cancel.isPending} onClick={() => cancel.mutate()}>{t("picker_cancel_download")}</button></>
      : <button type="button" className="aktion" onClick={() => download.mutate()}>{label}</button>}
    {error && <ErrorState error={error} />}
  </div>;
}
