import { useQuery } from "@tanstack/react-query";
import { useI18n } from "../react/i18n";
import { Dialog, ErrorState } from "../react/ui";
import type { Song } from "../types";
import { MasterCurveForm } from "./MasterCurveForm";
import { MasterCurveProgress } from "./MasterCurveProgress";
import { MasterCurveRow } from "./MasterCurveRow";
import { curvesQuery } from "./curves";
import type { CurveMeasurement } from "./useCurveMeasurement";

/** Create, rename and delete target curves in a separate dialog. */
export function MasterCurves({ song, disabled, measurement, open, onClose }: {
  song: Song; disabled: boolean; measurement: CurveMeasurement; open: boolean; onClose: () => void;
}) {
  const { t } = useI18n(), curves = useQuery(curvesQuery());
  return <Dialog open={open} title={t("master_curves")} onClose={onClose} className="master-curves-dialog">
    <h2>{t("master_curves")}</h2>
    <p className="small">{t("master_curves_hint")}</p>
    {curves.error && <ErrorState error={curves.error} retry={() => void curves.refetch()} />}
    {!!curves.data?.length && <ul className="master-curve-list">
      {curves.data.map(curve => <MasterCurveRow key={curve.id} curve={curve} disabled={disabled} />)}
    </ul>}
    <MasterCurveForm song={song} disabled={disabled} measurement={measurement} />
    {open && measurement.measuring && <MasterCurveProgress measurement={measurement} />}
    <div className="submit"><button type="button" className="sek" onClick={onClose}>{t("desktop_close")}</button></div>
  </Dialog>;
}
