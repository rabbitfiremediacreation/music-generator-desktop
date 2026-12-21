import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import type { Song } from "../types";
import { MasterCurveForm } from "./MasterCurveForm";
import { MasterCurveRow } from "./MasterCurveRow";
import { curvesQuery } from "./curves";
import type { MasterCurve } from "./types";

/**
 * Compute, rename and delete own target curves. A new curve becomes the choice of the open master. The library is
 * read once the section was opened. A measurement goes on while the section is closed again.
 */
export function MasterCurves({ song, disabled, onCreated }: { song: Song; disabled: boolean; onCreated: (curve: MasterCurve) => void }) {
  const { t } = useI18n(), curves = useQuery(curvesQuery()), [opened, setOpened] = useState(false);
  return <details className="master-mix" onToggle={event => { if (event.currentTarget.open) setOpened(true); }}>
    <summary>{t("master_curves")}</summary>
    <p className="small">{t("master_curves_hint")}</p>
    {curves.error && <ErrorState error={curves.error} retry={() => void curves.refetch()} />}
    {!!curves.data?.length && <ul className="master-curve-list">
      {curves.data.map(curve => <MasterCurveRow key={curve.id} curve={curve} disabled={disabled} />)}
    </ul>}
    {opened && <MasterCurveForm song={song} disabled={disabled} onCreated={onCreated} />}
  </details>;
}
