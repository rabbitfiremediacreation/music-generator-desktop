import { useId, type ReactNode } from "react";
import { useI18n } from "../react/i18n";
import { flashText } from "./messages";
import { qualityName } from "./quality";
import type { FlashSampler } from "./types";
import "./flash.css";

/** One choice between step counts, shown by the names of their levels. */
export function QualityLevels({ name, steps, sampler, value, disabled, hint, onChange }: {
  name: string; steps: readonly number[]; sampler?: FlashSampler; value: number; disabled?: boolean; hint: ReactNode; onChange: (steps: number) => void;
}) {
  const text = flashText(useI18n().language), id = useId();
  return <fieldset className="field flash-quality" aria-describedby={id} disabled={disabled}>
    <legend className="lbl">{text.quality}</legend>
    <div className="flash-quality-levels">
      {steps.map(item => <label key={item}>
        <input type="radio" name={name} value={item} checked={item === value} onChange={() => onChange(item)} />
        <span>{qualityName(item, text, sampler)}</span>
      </label>)}
    </div>
    <span className="small" id={id}>{hint}</span>
  </fieldset>;
}
