import { useId } from "react";

interface Props<T extends string> {
  legend: string; options: readonly { value: T; label: string; hint?: string; disabled?: boolean }[]; value: T;
  hint?: string; layout?: "row" | "wrap" | "compact" | "cards"; disabled?: boolean; onChange: (value: T) => void;
}

/** Exclusive options that behave as one radio group for keyboards and screen readers. */
export function MasterChoice<T extends string>({ legend, options, value, hint, layout = "row", disabled, onChange }: Props<T>) {
  const id = useId();
  return <fieldset className="master-choice" data-layout={layout} disabled={disabled} aria-describedby={hint ? `${id}-hint` : undefined}>
    <legend className="lbl">{legend}</legend>
    <div className="master-choice-options">
      {options.map(option => <label key={option.value}>
        <input type="radio" name={id} value={option.value} checked={option.value === value} disabled={option.disabled} aria-label={option.label}
          aria-describedby={option.hint ? `${id}-${option.value}` : undefined} onChange={() => onChange(option.value)} />
        <span>{option.label}{option.hint && <small id={`${id}-${option.value}`}>{option.hint}</small>}</span>
      </label>)}
    </div>
    {hint && <span className="small" id={`${id}-hint`}>{hint}</span>}
  </fieldset>;
}
