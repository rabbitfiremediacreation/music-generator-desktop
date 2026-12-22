import { useId } from "react";
import { useI18n } from "../react/i18n";

interface Props { label: string; hint: string; value: number; disabled: boolean; onChange: (value: number) => void }

/** A strength from 0 to 100 % with an explanation below. */
export function MasterPercent({ label, hint, value, disabled, onChange }: Props) {
  const { language } = useI18n(), id = useId();
  const text = (value / 100).toLocaleString(language, { style: "percent" });
  return <div className="master-percent">
    <label>
      <span>{label}</span>
      <input type="range" min={0} max={100} step={1} value={value} disabled={disabled} aria-valuetext={text} aria-describedby={`${id}-hint`}
        onChange={event => onChange(event.currentTarget.valueAsNumber)} />
      <output>{text}</output>
    </label>
    <span className="small" id={`${id}-hint`}>{hint}</span>
  </div>;
}
