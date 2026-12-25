import { useI18n } from "../../react/i18n";
import { Checkpoints } from "../adapters/Checkpoints";
import { Comparison } from "../adapters/Comparison";
import { useSizes, workTime } from "./format";
import { betterThanResult } from "./held-out";
import { HeldOutChart } from "./HeldOutChart";
import { JobActions } from "./JobActions";
import { LossChart } from "./LossChart";
import { Phases } from "./Phases";
import { isActive, type Job } from "./types";

/** One training: what it is doing or how it ended, and what can be done with it. */
export function JobCard({ job, dataset, visible }: { job: Job; dataset: string; visible: boolean }) {
  const { t, language } = useI18n(), { memory } = useSizes(), number = new Intl.NumberFormat(language);
  const active = isActive(job), name = job.trainer_name, better = betterThanResult(job);
  const date = new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" }).format(new Date(job.created_at));
  const facts = [
    t("training_steps", number.format(job.options.steps)),
    job.seconds >= 1 && t("training_duration", workTime(job.seconds)),
    job.peak_memory_bytes && t("training_peak_memory", memory(job.peak_memory_bytes)),
  ].filter(Boolean).join(" · ");
  return <article className="queue-card training-job" data-state={job.status} aria-label={`${name}, ${date}`}>
    <header>
      <h3>{name}</h3>
      <strong className="training-state" data-ready={job.status === "done"} role="status">{t(`training_status_${job.status}`)}</strong>
      <time className="small" dateTime={job.created_at}>{date}</time>
    </header>
    <p className="small">{facts}</p>
    {job.error && <div className="setup-error" role="alert">
      <p>{t(job.error)}</p>
      {job.error_clip && <p>{t("training_error_clip", job.error_clip)}</p>}
    </div>}
    {job.status === "queued" && <p className="small">{t("training_queued_hint")}</p>}
    {(job.status === "running" || job.status === "stopping") && <Phases job={job} />}
    {job.status === "running" && <p className="small">{t("training_running_hint")}</p>}
    {job.status === "done" && <p>{t("training_done_hint")}{better !== undefined && ` ${t("training_better_step", number.format(better))}`}</p>}
    <Course job={job} dataset={dataset} />
    {!active && job.checkpoints.length > 0 && <Comparison job={job} dataset={dataset} active={visible} />}
    <JobActions job={job} dataset={dataset} />
  </article>;
}

/** The curves and the checkpoints. A finished training folds them in, because its result matters more. */
function Course({ job, dataset }: { job: Job; dataset: string }) {
  const { t } = useI18n();
  if (job.losses.length < 2 && job.checkpoints.length === 0) return null;
  return <details open={job.status !== "done"}>
    <summary>{t("training_course")}</summary>
    <div className="training-course">
      <HeldOutChart job={job} />
      {job.losses.length > 1 && <LossChart points={job.losses} />}
      <Checkpoints job={job} dataset={dataset} />
    </div>
  </details>;
}
