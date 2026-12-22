import { useI18n } from "../react/i18n";
import type { CurveMeasurement } from "./useCurveMeasurement";

/** The song that is being measured and the way to stop it. */
export function MasterCurveProgress({ measurement: { progress, cancel } }: { measurement: CurveMeasurement }) {
  const { t, language } = useI18n(), number = (value: number) => value.toLocaleString(language);
  return <div className="master-curve-progress">
    {progress && <>
      <span className="small" role="status">{t("master_curve_progress", number(progress.done + 1), number(progress.total))}</span>
      <progress max={progress.total} value={progress.done} aria-label={t("master_curve_compute")} />
    </>}
    <button type="button" className="sek" onClick={cancel}>{t("master_curve_cancel")}</button>
  </div>;
}
