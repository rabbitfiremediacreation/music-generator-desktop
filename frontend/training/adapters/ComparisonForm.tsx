import { useQuery } from "@tanstack/react-query";
import { useState, type FormEvent } from "react";
import { InferenceSlider } from "../../react/generation/InferenceSlider";
import { useI18n } from "../../react/i18n";
import { ErrorState } from "../../react/ui";
import { useJobChange } from "../jobs/data";
import { bestStep } from "../jobs/held-out";
import type { Job } from "../jobs/types";
import { adaptersApi, offerQuery } from "./api";
import { useAdapterNames } from "./names";

const MOST_ADAPTERS = 3;
const NEUTRAL = "A calm instrumental with piano, warm bass and light drums";

/** The last adapter and the recommended one are worth hearing first. The middle one stands in for the latter. */
function firstChoice(job: Job) {
  const steps = job.checkpoints, last = steps[steps.length - 1], best = bestStep(job);
  return [...new Set([best === undefined || best === last ? steps[Math.floor((steps.length - 1) / 2)] : best, last])];
}

/** Choose what is compared. Everything else is the same for all pieces. */
export function ComparisonForm({ job, onQueued }: { job: Job; onQueued: () => void }) {
  const { t } = useI18n(), nameOf = useAdapterNames(job);
  const [steps, setSteps] = useState(() => firstChoice(job)), [strength, setStrength] = useState(1), [neutral, setNeutral] = useState(NEUTRAL);
  const offer = useQuery(offerQuery(job.id));
  const start = useJobChange(async () => {
    await adaptersApi.compare(job.id, { steps, strength, neutral: neutral.trim() });
    onQueued();
  });
  const toggle = (step: number) => setSteps(steps.includes(step) ? steps.filter(item => item !== step) : [...steps, step]);
  const submit = (event: FormEvent) => { event.preventDefault(); start.mutate(); };
  const heldOut = offer.data?.held_out, pieces = (steps.length + 1) * (heldOut ? 2 : 1);
  const blocked = !offer.data || Boolean(offer.data.problem) || steps.length === 0 || !neutral.trim();
  return <form onSubmit={submit}>
    <p>{t("training_compare_hint")}</p>
    <fieldset className="training-lengths">
      <legend className="lbl">{t("training_compare_steps")}</legend>
      {job.checkpoints.map(step => <label key={step}>
        <input type="checkbox" checked={steps.includes(step)} disabled={!steps.includes(step) && steps.length >= MOST_ADAPTERS} onChange={() => toggle(step)} />
        <span>{nameOf(step)}</span>
      </label>)}
    </fieldset>
    <div>
      <InferenceSlider name="training_strength" label={t("training_strength")} min={0.05} max={2} step={0.05} value={strength} defaultValue={1} onChange={setStrength} />
      <p className="small">{t("training_strength_hint")}</p>
    </div>
    {heldOut && <div><span className="lbl">{t("training_held_out", heldOut.recording)}</span><p className="training-caption">{heldOut.caption}</p></div>}
    {offer.data && !heldOut && <p className="small">{t("training_no_held_out")}</p>}
    <label className="field"><span className="lbl">{t("training_neutral")}</span>
      <textarea rows={2} maxLength={1000} value={neutral} onChange={event => setNeutral(event.currentTarget.value)} /></label>
    {offer.data?.problem && <p className="setup-error" role="alert">{t(offer.data.problem)}</p>}
    {(offer.error ?? start.error) && <ErrorState error={offer.error ?? start.error} />}
    <div className="training-actions">
      <button type="submit" className="aktion" disabled={blocked || start.isPending}>{t("training_compare_start")}</button>
      <span className="small">{t("training_compare_count", pieces)}</span>
    </div>
    <p className="small">{t("training_compare_private")}{job.samples.length > 0 && ` ${t("training_compare_replaces")}`}</p>
  </form>;
}
