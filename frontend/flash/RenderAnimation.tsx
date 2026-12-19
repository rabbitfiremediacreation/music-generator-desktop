import type { CSSProperties } from "react";
import "./render-animation.css";

const heights = Array.from({ length: 64 }, (_, index) =>
  Math.round(18 + 82 * Math.abs(Math.sin(index * .43 + .6) * Math.cos(index * .13))));
const sparks = Array.from({ length: 14 }, (_, index) => index);

function Wave({ className }: { className: string }) {
  return <div className={className}>{heights.map((height, index) =>
    <i key={index} style={{ "--i": index, height: `${height}%` } as CSSProperties} />)}</div>;
}

/** A rough waveform that becomes fine behind a beam at `percent`. The `ultra` variant belongs to the level of the same name. */
export function RenderAnimation({ percent, ultra, waiting }: { percent: number; ultra: boolean; waiting: boolean }) {
  return <div className="render-stage" aria-hidden="true" data-ultra={ultra || undefined} data-waiting={waiting || undefined}
    style={{ "--done": `${percent}%` } as CSSProperties}>
    {ultra && <span className="render-rays" />}
    <Wave className="render-wave raw" />
    <Wave className="render-wave fine" />
    <span className="render-beam">
      {ultra && sparks.map(index => <b key={index} style={{ "--i": index } as CSSProperties} />)}
    </span>
    {ultra && <strong className="render-ultra">ULTRA</strong>}
  </div>;
}
