import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState, type FormEvent } from "react";
import { createPortal } from "react-dom";
import { useI18n } from "../../react/i18n";
import { loraName } from "../../react/models/lora-labels";
import { invalidateModels } from "../../react/models/model-state";
import { Dialog, ErrorState } from "../../react/ui";
import type { Job } from "../jobs/types";
import { adaptersApi } from "./api";
import { suggestedName } from "./names";

interface Props { job: Job; dataset: string; step: number }

/** Opens the dialog that adds one adapter of a training to the LoRAs of its model. */
export function TakeOver({ label, title = label, main = false, ...adapter }: Props & { label: string; title?: string; main?: boolean }) {
  const [open, setOpen] = useState(false);
  return <>
    <button type="button" className={main ? "aktion" : "sek"} aria-haspopup="dialog" aria-label={title} onClick={() => setOpen(true)}>{label}</button>
    {open && createPortal(<TakeOverDialog {...adapter} onClose={() => setOpen(false)} />, document.body)}
  </>;
}

/** Asks for a name first and then says where the adapter can be found. */
function TakeOverDialog({ job, dataset, step, onClose }: Props & { onClose: () => void }) {
  const { t } = useI18n(), client = useQueryClient();
  const [name, setName] = useState(() => suggestedName(dataset, job, step));
  const add = useMutation({
    mutationFn: () => adaptersApi.takeOver(job.id, step, name.trim()), networkMode: "always", onSettled: () => invalidateModels(client),
  });
  const submit = (event: FormEvent) => { event.preventDefault(); add.mutate(); };
  return <Dialog open title={t("training_take_title")} onClose={onClose} busy={add.isPending} className="training-take-over">
    <h2>{t("training_take_title")}</h2>
    {add.data ? <>
      <p role="status">{t("training_taken", loraName(add.data), job.trainer_name)}</p>
      <div className="training-actions"><button type="button" className="aktion" autoFocus onClick={onClose}>{t("desktop_close")}</button></div>
    </> : <form onSubmit={submit}>
      <p>{t("training_take_hint", job.trainer_name)}</p>
      <label className="field"><span className="lbl">{t("training_take_name")}</span>
        <input value={name} maxLength={100} autoFocus onChange={event => setName(event.currentTarget.value)} /></label>
      {job.license && <p className="small">{t(job.license)}</p>}
      {add.error && <ErrorState error={add.error} />}
      <div className="training-actions">
        <button type="submit" className="aktion" disabled={add.isPending || !name.trim()}>{t("training_take")}</button>
        <button type="button" className="sek" disabled={add.isPending} onClick={onClose}>{t("cancel")}</button>
      </div>
    </form>}
  </Dialog>;
}
