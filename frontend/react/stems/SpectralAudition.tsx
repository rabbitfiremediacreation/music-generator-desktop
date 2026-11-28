import { useMemo } from "react";
import { stemApi, type RepairSelection } from "../../stems";
import { AuditionLoop } from "./AuditionLoop";

/** A/B loop of a repair selection before and after the repair, without applying it. */
export function SpectralAudition({ id, role, rate, selection }: {
  id: string; role: string; rate: number; selection?: RepairSelection;
}) {
  const load = useMemo(() => selection && (() => stemApi.spectralAudition(id, role, selection)), [id, role, selection]);
  return <AuditionLoop rate={rate} load={load} />;
}
