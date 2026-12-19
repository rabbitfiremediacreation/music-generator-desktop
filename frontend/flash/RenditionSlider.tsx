import { useState, type CSSProperties } from "react";
import { useI18n } from "../react/i18n";
import { flashText } from "./messages";
import { levelSteps, qualityName } from "./quality";
import { QualityMeter } from "./QualityMeter";
import type { FlashSampler } from "./types";
import "./rendition-slider.css";

interface Props { levels: number[]; sampler?: FlashSampler; value: number; busy: boolean; onSelect: (steps: number) => void }

/** Preview while dragging and switch the audio once on release. Keyboard changes apply immediately. */
export function RenditionSlider({ levels, sampler, value, busy, onSelect }: Props) {
  const text = flashText(useI18n().language);
  const [drag, setDrag] = useState<number>();
  const steps = drag ?? value, index = levels.indexOf(steps), label = qualityName(steps, text, sampler);
  function commit(next: number) {
    setDrag(undefined);
    if (!busy && next !== value) onSelect(next);
  }
  return <div className="flash-current-quality" title={text.quality_steps(steps)}>
    <span className="lbl">{text.quality}</span>
    {levels.length > 1 && <div className="rendition-slider" data-ultra={steps === levelSteps("ultra", sampler) || undefined}
      style={{ "--position": index / (levels.length - 1) } as CSSProperties}>
      <input type="range" min={0} max={levels.length - 1} value={index} aria-label={text.quality} aria-valuetext={label} aria-disabled={busy}
        onPointerDown={event => {
          if (busy) return;
          event.currentTarget.setPointerCapture(event.pointerId);
          setDrag(value);
        }}
        onPointerUp={event => commit(levels[event.currentTarget.valueAsNumber])}
        onPointerCancel={() => setDrag(undefined)}
        onChange={event => {
          const next = levels[event.currentTarget.valueAsNumber];
          if (drag === undefined) commit(next);
          else setDrag(next);
        }} />
    </div>}
    <span className="rendition-level"><QualityMeter steps={steps} sampler={sampler} />{label}</span>
  </div>;
}
