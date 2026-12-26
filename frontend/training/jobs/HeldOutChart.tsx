import { useI18n } from "../../react/i18n";
import { bestStep, heldOutChanges } from "./held-out";
import { StepChart } from "./StepChart";
import type { Job } from "./types";

/** Whether a training still learns the style: the change of the loss for recordings it does not learn from. */
export function HeldOutChart({ job }: { job: Job }) {
  const { t, language } = useI18n(), points = heldOutChanges(job);
  if (points.length < 2) return null;
  const number = new Intl.NumberFormat(language);
  const change = new Intl.NumberFormat(language, { style: "percent", minimumFractionDigits: 1, maximumFractionDigits: 1, signDisplay: "exceptZero" });
  const lowest = points.reduce((best, point) => point[1] < best[1] ? point : best), last = points[points.length - 1];
  return <StepChart points={points} lowest={lowest[1]} marked={bestStep(job)} hint={t("training_held_out_hint")}
    label={t("training_held_out_chart", change.format(lowest[1]), number.format(lowest[0]), change.format(last[1]), number.format(last[0]))}
    describe={([step, value]) => t("training_held_out_point", number.format(step), change.format(value))} />;
}
