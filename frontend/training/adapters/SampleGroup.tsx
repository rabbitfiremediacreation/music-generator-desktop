import { useI18n } from "../../react/i18n";
import { modelErrorText } from "../../expert-mode";
import type { Job } from "../jobs/types";
import { useAdapterNames } from "./names";
import { SampleAudio } from "./SampleAudio";
import { TakeOver } from "./TakeOver";
import type { Sample } from "./types";
import { useSamplePlayer } from "./useSamplePlayer";

/** Versions of the same music. Changing between them goes on at the same position. */
export function SampleGroup({ job, dataset, samples, active }: { job: Job; dataset: string; samples: Sample[]; active: boolean }) {
  const { t, language } = useI18n(), nameOf = useAdapterNames(job), finished = samples.filter(({ status }) => status === "done");
  const player = useSamplePlayer(finished.map(({ id }) => id), active);
  const chosen = finished.find(({ id }) => id === player.chosen), strength = samples.find(sample => sample.strength !== null)?.strength;
  const number = new Intl.NumberFormat(language, { maximumFractionDigits: 2 });
  const title = t(samples[0].prompt === "held_out" ? "training_compare_held_out" : "training_neutral");
  return <section className="training-samples" aria-label={title}>
    <h4>{title}</h4>
    <p className="training-caption">{samples[0].caption}</p>
    {typeof strength === "number" && <p className="small">{t("training_strength")}: {number.format(strength)}</p>}
    <div className="training-versions" role="group" aria-label={t("training_compare_versions")}>
      {samples.map(sample => <button key={sample.id} type="button" className="sek" aria-pressed={sample.id === chosen?.id}
        disabled={sample.status !== "done"} onClick={() => player.choose(sample.id)}>
        <span>{nameOf(sample.step)}</span>
        {sample.status !== "done" && <span className="small">{t(`queue_${sample.status}`)}</span>}
      </button>)}
    </div>
    {finished.map(({ id, step }) => <SampleAudio key={id} id={id} label={nameOf(step)} hidden={id !== chosen?.id} bind={player.bind(id)} />)}
    {samples.filter(({ status }) => status === "error").map(({ id, step, error }) => <p key={id} className="setup-error">
      {nameOf(step)}: {t("training_sample_failed")}{error && ` ${modelErrorText(error, t)}`}
    </p>)}
    {chosen && chosen.step !== null && <div className="training-actions">
      <TakeOver job={job} dataset={dataset} step={chosen.step} label={t("training_take_chosen", nameOf(chosen.step))} />
    </div>}
  </section>;
}
