import { confirm } from "@tauri-apps/plugin-dialog";
import { useI18n } from "../../react/i18n";
import { ErrorState } from "../../react/ui";
import { useAdapterNames } from "../adapters/names";
import { TakeOver } from "../adapters/TakeOver";
import { jobsApi } from "./api";
import { useJobChange } from "./data";
import { betterThanResult } from "./held-out";
import { isActive, type Job } from "./types";

/** Stop a training, keep its result, or continue, repeat and delete one that has ended. */
export function JobActions({ job, dataset }: { job: Job; dataset: string }) {
  const { t } = useI18n(), result = job.status === "done" ? job.checkpoints.at(-1) : undefined;
  const nameOf = useAdapterNames(job), better = betterThanResult(job);
  const change = useJobChange((run: () => Promise<unknown>) => run());
  const sure = (action: string) => confirm(t(`${action}_sure`), { title: t(action), kind: "warning" });
  const button = (action: string, run: () => Promise<unknown>, main = false) =>
    <button type="button" className={main ? "aktion" : "sek"} disabled={change.isPending || job.status === "stopping"}
      onClick={() => change.mutate(run)}>{t(action)}</button>;
  const restart = async () => {
    if (job.checkpoints.length === 0 || await sure("training_restart")) await jobsApi.restart(job.id);
  };
  const remove = async () => { if (await sure("training_delete_job")) await jobsApi.delete(job.id); };
  const ended = job.status === "stopped" || job.status === "failed";
  const mismatch = job.error === "training_error_checkpoint_mismatch";
  return <>
    <div className="training-actions">
      {result !== undefined && <TakeOver job={job} dataset={dataset} step={result} label={t("training_take_result")} main />}
      {better !== undefined && <TakeOver job={job} dataset={dataset} step={better} label={t("training_take_chosen", nameOf(better))} />}
      {isActive(job) && button("training_stop", () => jobsApi.stop(job.id))}
      {ended && !mismatch && button("training_resume", () => jobsApi.resume(job.id), true)}
      {ended && button("training_restart", restart, mismatch)}
      {!isActive(job) && button("training_delete_job", remove)}
    </div>
    {change.error && <ErrorState error={change.error} />}
  </>;
}
