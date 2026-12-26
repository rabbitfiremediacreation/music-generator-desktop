import { useI18n } from "../../react/i18n";
import type { Job } from "../jobs/types";
import { useAdapterNames } from "./names";
import { TakeOver } from "./TakeOver";

/** Every adapter a training has saved so far. Each of them can be kept. */
export function Checkpoints({ job, dataset }: { job: Job; dataset: string }) {
  const { t, language } = useI18n(), nameOf = useAdapterNames(job), number = new Intl.NumberFormat(language);
  if (job.checkpoints.length === 0) return null;
  return <section aria-label={t("training_checkpoints")}>
    <h4>{t("training_checkpoints")}</h4>
    <ul className="training-checkpoints">
      {job.checkpoints.map(step => <li key={step}>
        <span>{nameOf(step)}</span>
        <TakeOver job={job} dataset={dataset} step={step} label={t("training_take")} title={t("training_take_step", number.format(step))} />
      </li>)}
    </ul>
  </section>;
}
