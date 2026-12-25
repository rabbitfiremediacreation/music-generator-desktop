import { useQuery } from "@tanstack/react-query";
import { confirm } from "@tauri-apps/plugin-dialog";
import { useI18n } from "../react/i18n";
import { ErrorState, LoadingState } from "../react/ui";
import { trainingApi } from "./api";
import { CommitField } from "./CommitField";
import { datasetQuery, useTrainingChange, useTrainingRefresh } from "./data";
import { ImportStatus } from "./ImportStatus";
import { jobsQuery } from "./jobs/data";
import { Trainings } from "./jobs/Trainings";
import { Readiness } from "./Readiness";
import { RecordingCard } from "./RecordingCard";
import { RecordingSources } from "./RecordingSources";
import type { Dataset, DatasetChange } from "./types";
import type { Imports } from "./useImports";

const trainingClips = ({ recordings }: Dataset) =>
  recordings.filter(({ split }) => split === "train").reduce((sum, { clips }) => sum + clips.length, 0);

/** One dataset with its recordings and everything that is still missing. */
export function DatasetView({ id, active, imports, onBack }: { id: string; active: boolean; imports: Imports; onBack: () => void }) {
  const { t } = useI18n(), refresh = useTrainingRefresh();
  const { data: dataset, error, isPending, refetch } = useQuery(datasetQuery(id));
  const trainings = useQuery(jobsQuery(id)).data?.length ?? 0;
  const importing = imports.busy && imports.progress?.dataset === id;
  const update = (change: DatasetChange) => trainingApi.update(id, change).then(refresh);
  const remove = useTrainingChange(async (name: string) => {
    const question = trainings ? t("training_delete_dataset_jobs_sure", name, trainings) : t("training_delete_dataset_sure", name);
    const sure = await confirm(question, { title: t("training_delete_dataset"), kind: "warning" });
    if (!sure) return;
    await trainingApi.delete(id);
    onBack();
  });
  return <>
    <header className="queue-heading">
      <h1 id="training-title">{dataset?.name ?? t("workspace_training")}</h1>
      <div>
        <button type="button" className="sek" onClick={onBack}>{t("training_back")}</button>
        {dataset && <button type="button" className="sek" disabled={remove.isPending || importing} onClick={() => remove.mutate(dataset.name)}>{t("training_delete_dataset")}</button>}
      </div>
    </header>
    {isPending && <LoadingState />}
    {error && <ErrorState error={error} retry={() => void refetch()} />}
    {remove.error && <ErrorState error={remove.error} />}
    {dataset && <div className="training-dataset">
      <section className="queue-card training-fields" aria-label={t("training_dataset")}>
        <CommitField label={t("training_dataset_name")} value={dataset.name} maxLength={120} onSave={name => update({ name })} />
        <CommitField label={t("training_trigger")} hint={t("training_trigger_hint")} value={dataset.trigger_word} maxLength={60}
          onSave={trigger_word => update({ trigger_word })} />
      </section>
      <RecordingSources dataset={id} imports={imports} />
      {imports.progress?.dataset === id && <ImportStatus progress={imports.progress} onCancel={imports.cancel} />}
      <Readiness dataset={dataset} />
      {(dataset.ready || trainings > 0) && <Trainings dataset={id} name={dataset.name} ready={dataset.ready}
        clips={trainingClips(dataset)} heldOut={dataset.recordings.some(({ split }) => split === "held_out")} visible={active} />}
      <ul className="training-recordings" aria-label={t("training_recordings")}>
        {dataset.recordings.map(recording => <RecordingCard key={recording.id} recording={recording} active={active} />)}
      </ul>
    </div>}
  </>;
}
