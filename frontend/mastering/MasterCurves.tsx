import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import type { Song } from "../types";
import { MasterCurveForm } from "./MasterCurveForm";
import { MasterCurveProgress } from "./MasterCurveProgress";
import { MasterCurveRow } from "./MasterCurveRow";
import { curvesQuery } from "./curves";
import type { CurveMeasurement } from "./useCurveMeasurement";

/**
 * Compute, rename and delete own target curves. The library is read once the section was opened. A measurement goes on
 * while the section is closed again and can always be stopped, so its progress stands below the section.
 */
export function MasterCurves({ song, disabled, measurement }: { song: Song; disabled: boolean; measurement: CurveMeasurement }) {
  const { t } = useI18n(), curves = useQuery(curvesQuery()), [opened, setOpened] = useState(false);
  return <>
    <details className="master-mix" onToggle={event => { if (event.currentTarget.open) setOpened(true); }}>
      <summary>{t("master_curves")}</summary>
      <p className="small">{t("master_curves_hint")}</p>
      {curves.error && <ErrorState error={curves.error} retry={() => void curves.refetch()} />}
      {!!curves.data?.length && <ul className="master-curve-list">
        {curves.data.map(curve => <MasterCurveRow key={curve.id} curve={curve} disabled={disabled} />)}
      </ul>}
      {opened && <MasterCurveForm song={song} disabled={disabled} measurement={measurement} />}
    </details>
    {measurement.compute.isPending && <MasterCurveProgress measurement={measurement} />}
  </>;
}
