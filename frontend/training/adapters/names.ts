import { useI18n } from "../../react/i18n";
import { bestStep } from "../jobs/held-out";
import type { Job } from "../jobs/types";

const LONGEST_DATASET_NAME = 40;

/** Names for the adapters of a training. The last step of a finished one is its result, another one can be recommended. */
export function useAdapterNames(job: Job) {
  const { t, language } = useI18n(), number = new Intl.NumberFormat(language);
  const result = job.status === "done" ? job.checkpoints.at(-1) : undefined, best = bestStep(job);
  const role = (step: number) => step === result ? "training_result" : step === best ? "training_recommended" : null;
  return (step: number | null) => {
    if (step === null) return t("training_without_adapter");
    const name = t("training_step", number.format(step)), special = role(step);
    return special ? `${t(special)} · ${name}` : name;
  };
}

/** A name that still tells the adapters apart in the list of a model. */
export function suggestedName(dataset: string, job: Job, step: number) {
  const short = dataset.length > LONGEST_DATASET_NAME ? `${dataset.slice(0, LONGEST_DATASET_NAME - 1).trimEnd()}…` : dataset;
  return `${short} · ${job.trainer_name} · ${step}`;
}
