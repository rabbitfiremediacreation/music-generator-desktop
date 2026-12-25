import { confirm } from "@tauri-apps/plugin-dialog";
import { useJobProgress } from "../../react/generation/GenerationStatus";
import { useI18n } from "../../react/i18n";
import { ErrorState } from "../../react/ui";
import { useJobChange } from "../jobs/data";
import type { Job } from "../jobs/types";
import { adaptersApi } from "./api";
import { SampleGroup } from "./SampleGroup";
import { isPending, type Sample } from "./types";

interface Props { job: Job; dataset: string; active: boolean; renewing: boolean; onRenew: () => void }

/** The pieces of a comparison, one group for each description. */
export function ComparisonResults({ job, dataset, active, renewing, onRenew }: Props) {
  const { t } = useI18n(), pending = job.samples.filter(isPending);
  const change = useJobChange((run: () => Promise<unknown>) => run());
  const remove = async () => {
    const sure = await confirm(t("training_compare_delete_sure"), { title: t("training_compare_delete"), kind: "warning" });
    if (sure) await adaptersApi.deleteComparison(job.id);
  };
  const groups = [job.samples.filter(({ prompt }) => prompt === "held_out"), job.samples.filter(({ prompt }) => prompt === "neutral")];
  return <>
    {pending.length > 0 && <ComparisonProgress samples={job.samples} />}
    {groups.filter(samples => samples.length > 0).map(samples =>
      <SampleGroup key={samples[0].id} job={job} dataset={dataset} samples={samples} active={active} />)}
    <div className="training-actions">
      {pending.length > 0
        ? <button type="button" className="sek" disabled={change.isPending}
          onClick={() => change.mutate(() => adaptersApi.stopSamples(pending.map(({ id }) => id)))}>{t("cancel")}</button>
        : <button type="button" className="sek" aria-expanded={renewing} onClick={onRenew}>{t("training_compare_new")}</button>}
      <button type="button" className="sek" disabled={change.isPending} onClick={() => change.mutate(remove)}>{t("training_compare_delete")}</button>
    </div>
    {change.error && <ErrorState error={change.error} />}
  </>;
}

/** Counts the finished pieces. The one being made moves the bar on in between. */
function ComparisonProgress({ samples }: { samples: Sample[] }) {
  const { t } = useI18n(), running = samples.find(({ status }) => status === "running");
  const percent = useJobProgress(running?.id ?? "")?.overall_percent ?? 0;
  const done = samples.filter(sample => !isPending(sample)).length, label = t("training_compare_progress", done, samples.length);
  return <div className="training-comparison-progress">
    <span role="status">{label}</span>
    <progress className="song-activity-meter" max={samples.length} value={done + percent / 100} aria-label={label} />
  </div>;
}
