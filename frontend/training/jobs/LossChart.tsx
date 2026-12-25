import { useI18n } from "../../react/i18n";
import { StepChart } from "./StepChart";
import type { LossPoint } from "./types";

/** The loss of the trained clips. Its axis begins at 0, so small changes look small. */
export function LossChart({ points }: { points: LossPoint[] }) {
  const { t, language } = useI18n(), number = new Intl.NumberFormat(language, { maximumFractionDigits: 3 });
  const [firstStep, firstLoss] = points[0], [lastStep, lastLoss] = points[points.length - 1];
  return <StepChart points={points} lowest={0} hint={t("training_loss_hint")}
    label={t("training_loss_chart", number.format(firstLoss), number.format(firstStep), number.format(lastLoss), number.format(lastStep))}
    describe={([step, loss]) => t("training_loss_point", number.format(step), number.format(loss))} />;
}
