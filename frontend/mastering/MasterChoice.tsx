import { useId } from "react";
import { MasterInfo } from "./MasterInfo";

interface Props<T extends string> {
  legend: string; options: readonly { value: T; label: string; hint?: string; disabled?: boolean }[]; value: T;
  hint?: string; layout?: "row" | "two-column" | "compact" | "cards"; disabled?: boolean; onChange: (value: T) => void;
}

/** Exclusive options that behave as one radio group for keyboards and screen readers. */
export function MasterChoice<T extends string>({ legend, options, value, hint, layout = "row", disabled, onChange }: Props<T>) {
  const id = useId();
  return <fieldset className="master-choice" data-layout={layout} disabled={disabled} aria-describedby={hint ? `${id}-hint` : undefined}>
    <legend className="lbl"><span className="master-style-label">{legend}
      {hint && <MasterInfo id={`${id}-hint`} label={legend} text={hint} />}
    </span></legend>
    <div className="master-choice-options">
      {options.map(option => <div key={option.value} className="master-choice-option">
        <label>
          <input type="radio" name={id} value={option.value} checked={option.value === value} disabled={option.disabled} aria-label={option.label}
            aria-describedby={option.hint ? `${id}-${option.value}` : undefined} onChange={() => onChange(option.value)} />
          <span>{option.label}</span>
        </label>
        {option.hint && <MasterInfo id={`${id}-${option.value}`} label={option.label} text={option.hint} />}
      </div>)}
    </div>
  </fieldset>;
}
