import { useId } from "react";
import { useI18n } from "../react/i18n";
import { MasterHits } from "./MasterHits";
import { MasterInfo } from "./MasterInfo";
import type { MasterTransients as Transients } from "./types";

interface Props { value?: Transients; disabled: boolean; onChange: (value?: Transients) => void }

/** Shapes the hits of the whole song. Neutral controls leave the option out. */
export function MasterTransients({ value, disabled, onChange }: Props) {
  const { t } = useI18n(), id = useId(), label = t("master_transients");
  return <fieldset className="master-transients" disabled={disabled} aria-describedby={id}>
    <legend className="lbl"><span className="master-style-label">{label}
      <MasterInfo id={id} label={label} text={t("master_transients_hint")} />
    </span></legend>
    <MasterHits value={value} step={0.5} onChange={hits => onChange(hits.attack || hits.sustain ? hits : undefined)} />
  </fieldset>;
}
