import { useCallback, useRef, useState, type CSSProperties } from "react";
import { getLanguage, t } from "../../i18n.js";
import "./slider.css";

interface Props {
  name: string; label: string; title?: string; value: number; min: number; max: number; step?: number;
  exactMin?: number; exactMax?: number; language?: string; format?: "duration" | "bpm" | "temperature"; risk?: boolean;
  onChange: (value: number) => void;
}

export function Slider({ name, label, title, value: requested, min, max, exactMin = min, exactMax = max, step = 1, format, risk = false, language = getLanguage(), onChange }: Props) {
  const [editing, setEditing] = useState<number | null>(null);
  const clickStart = useRef<number | null>(null);
  const restoreFocus = useRef(false);
  const isBpm = format === "bpm";
  const rangeMin = Math.min(min, Math.max(exactMin, requested));
  const rangeMax = Math.max(max, Math.min(exactMax, requested));
  const value = isBpm && requested === 0 ? 0 : Math.min(rangeMax, Math.max(rangeMin, requested));
  const actual = isBpm && value === 0 ? min : value;
  const text = format === "duration" ? `${Math.floor(value / 60)}:${String(value % 60).padStart(2, "0")}` : format === "temperature" ? value.toFixed(2) : format === "bpm" && value <= min ? "AUTO" : String(value);
  const ariaText = format === "duration" ? t("vt_dur", Math.floor(value / 60), value % 60) : format === "bpm" ? value <= min ? t("vt_auto") : `${value} BPM` : text;
  const de = language === "de";
  const editLabel = format === "duration" ? de ? "Sekunden" : "seconds" : de ? "genauer Wert" : "exact value";
  const editTip = de ? "Doppelklick oder Eingabetaste für die direkte Eingabe" : "Double-click or press Enter to type a value";
  const rangeRef = useCallback((input: HTMLInputElement | null) => {
    if (input && restoreFocus.current) {
      restoreFocus.current = false;
      input.focus();
    }
  }, []);
  const editorRef = useCallback((input: HTMLInputElement | null) => {
    input?.focus();
    input?.select();
  }, []);

  function commit(input: HTMLInputElement) {
    const next = input.valueAsNumber;
    if (isBpm && next > 0 && next < min) {
      input.setCustomValidity(de ? `0 für Auto oder mindestens ${min} BPM eingeben.` : `Enter 0 for Auto or at least ${min} BPM.`);
    }
    if (!input.validity.valid || !Number.isFinite(next)) return false;
    if (next !== value) onChange(isBpm && next === min ? 0 : next);
    return true;
  }

  return <div className={`slider${risk ? " cpu-risk" : ""}`} data-fmt={format === "duration" ? "dur" : format === "temperature" ? "temp" : format === "bpm" ? "bpm" : "int"}
    style={{ "--p": rangeMax > rangeMin ? (actual - rangeMin) / (rangeMax - rangeMin) : 0 } as CSSProperties}>
    {editing === null ? <>
      <div className="fill" /><div className="knob"><span className={text === "AUTO" ? "small" : undefined}>{text}</span></div>
      <input ref={rangeRef} name={name} type="range" min={rangeMin} max={rangeMax} step={step} value={actual}
        aria-label={label} title={title ? `${title}\n${editTip}` : editTip} aria-valuetext={ariaText} aria-keyshortcuts="Enter"
        aria-describedby={risk ? "cpuGenerationWarning" : undefined}
        onChange={event => {
          const next = event.currentTarget.valueAsNumber;
          onChange(isBpm && next <= min ? 0 : next);
        }}
        onMouseDown={event => { if (event.detail < 2) clickStart.current = value; }}
        onDoubleClick={() => {
          const initial = clickStart.current ?? value;
          clickStart.current = null;
          // The native range may already have applied the clicks as a change.
          if (initial !== value) onChange(initial);
          setEditing(initial);
        }}
        onKeyDown={event => {
          if (event.key !== "Enter") return;
          event.preventDefault();
          setEditing(value);
        }} />
    </> : <input ref={editorRef} className="slider-editor" type="number" defaultValue={editing} required
      min={isBpm ? 0 : Number.isFinite(exactMin) ? exactMin : undefined} max={Number.isFinite(exactMax) ? exactMax : undefined} step={step === 1 || format === "duration" ? 1 : "any"}
      aria-label={`${label} (${editLabel})`}
      aria-describedby={risk ? "cpuGenerationWarning" : undefined}
      onInput={event => event.currentTarget.setCustomValidity("")}
      onBlur={event => {
        if (!restoreFocus.current) commit(event.currentTarget);
        setEditing(null);
      }}
      onKeyDown={event => {
        if (event.key !== "Enter" && event.key !== "Escape") return;
        event.preventDefault();
        event.stopPropagation();
        if (event.key === "Enter" && !commit(event.currentTarget)) {
          event.currentTarget.reportValidity();
          return;
        }
        restoreFocus.current = true;
        setEditing(null);
      }} />}
  </div>;
}
