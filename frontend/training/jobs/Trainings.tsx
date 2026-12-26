import { useQuery } from "@tanstack/react-query";
import { useI18n } from "../../react/i18n";
import { ErrorState, LoadingState } from "../../react/ui";
import { jobsQuery, trainersQuery } from "./data";
import { JobCard } from "./JobCard";
import { StartForm } from "./StartForm";
import { isActive } from "./types";
import "./jobs.css";

/** Everything about training a dataset: what runs, a form for a new training, and the earlier ones. */
export function Trainings({ dataset, name, ready, clips, heldOut, visible }: {
  dataset: string; name: string; ready: boolean; clips: number; heldOut: boolean; visible: boolean;
}) {
  const { t } = useI18n();
  const jobs = useQuery(jobsQuery(dataset)), trainers = useQuery({ ...trainersQuery(dataset), enabled: ready });
  const list = jobs.data ?? [], active = list.filter(isActive).reverse(), earlier = list.filter(job => !isActive(job));
  const error = jobs.error ?? trainers.error;
  return <section className="training-jobs" aria-labelledby="training-jobs-title">
    <h2 id="training-jobs-title">{t("training_jobs_title")}</h2>
    {error && <ErrorState error={error} retry={() => { void jobs.refetch(); void trainers.refetch(); }} />}
    {active.map(job => <JobCard key={job.id} job={job} dataset={name} visible={visible} />)}
    {ready && trainers.isPending && <LoadingState />}
    {!ready && <p className="small">{t("training_not_ready")}</p>}
    {ready && trainers.data?.length === 0 && <p role="status">{t("training_no_trainer")}</p>}
    {ready && trainers.data && trainers.data.length > 0 && <StartForm dataset={dataset} trainers={trainers.data} clips={clips} heldOut={heldOut} />}
    {earlier.length > 0 && <>
      <h3>{t("training_earlier")}</h3>
      {earlier.map(job => <JobCard key={job.id} job={job} dataset={name} visible={visible} />)}
    </>}
  </section>;
}
