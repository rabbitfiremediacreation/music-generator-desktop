import { useId } from "react";
import { useI18n } from "../react/i18n";
import { MasterInfo } from "./MasterInfo";

interface Props { label: string; hint: string; value: number; disabled: boolean; card?: boolean; onChange: (value: number) => void }

/** A strength from 0 to 100 % with a tooltip for its explanation. A card is a module of its own, which is off at 0 %. */
export function MasterPercent({ label, hint, value, disabled, card, onChange }: Props) {
  const { t, language } = useI18n(), id = useId();
  const text = card && !value ? t("master_off") : (value / 100).toLocaleString(language, { style: "percent" });
  const Control = card ? "fieldset" : "div";
  const caption = <span className="master-style-label">
    <label htmlFor={id}>{label}</label>
    <MasterInfo id={`${id}-hint`} label={label} text={hint} />
  </span>;
  return <Control className="master-percent">
    {card && <legend className="lbl">{caption}</legend>}
    <div className="master-percent-row">
      {!card && caption}
      <input id={id} type="range" min={0} max={100} step={1} value={value} disabled={disabled} aria-valuetext={text} aria-describedby={`${id}-hint`}
        onChange={event => onChange(event.currentTarget.valueAsNumber)} />
      <output htmlFor={id}>{text}</output>
    </div>
  </Control>;
}
