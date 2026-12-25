import { useQuery } from "@tanstack/react-query";
import { useState, type FormEvent } from "react";
import { useI18n } from "../react/i18n";
import { ErrorState, LoadingState } from "../react/ui";
import { audioTime } from "../song-result";
import { trainingApi } from "./api";
import { datasetsQuery, useTrainingChange } from "./data";

/** All datasets, newest first, and a field for a new one. */
export function DatasetList({ onOpen }: { onOpen: (id: string) => void }) {
  const { t } = useI18n(), [name, setName] = useState("");
  const datasets = useQuery(datasetsQuery());
  const create = useTrainingChange((name: string) => trainingApi.create(name).then(onOpen));
  const submit = (event: FormEvent) => { event.preventDefault(); create.mutate(name); };
  return <>
    <header className="queue-heading"><h1 id="training-title">{t("workspace_training")}</h1></header>
    <p className="training-intro">{t("training_intro")}</p>
    <form className="queue-card training-new" onSubmit={submit}>
      <label className="field"><span className="lbl">{t("training_dataset_name")}</span>
        <input value={name} maxLength={120} onChange={event => setName(event.currentTarget.value)} /></label>
      <button type="submit" className="aktion" disabled={!name.trim() || create.isPending}>{t("training_create")}</button>
    </form>
    {create.error && <ErrorState error={create.error} />}
    {datasets.isPending && <LoadingState />}
    {datasets.error && <ErrorState error={datasets.error} retry={() => void datasets.refetch()} />}
    {datasets.data?.length === 0 && <p role="status">{t("training_empty")}</p>}
    <ul className="training-datasets">
      {datasets.data?.map(dataset => <li key={dataset.id} className="queue-card">
        <button type="button" className="training-open" onClick={() => onOpen(dataset.id)}>{dataset.name}</button>
        <span className="small">{t("training_summary", dataset.recordings, audioTime(dataset.seconds))}</span>
        <span className="training-state" data-ready={dataset.ready}>{t(dataset.ready ? "training_ready" : "training_unfinished")}</span>
      </li>)}
    </ul>
  </>;
}
