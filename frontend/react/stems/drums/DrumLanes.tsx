import { useEffect, useEffectEvent, useRef, type PointerEvent } from "react";
import type { DrumHit } from "../../../drums";
import type { StemSpectrogram } from "../../../stems";
import { useI18n } from "../../i18n";
import { SpectralCanvas } from "../SpectralCanvas";
import { hitNear, moveHit, nudgeVelocity, toggleHit } from "./hits";
import { frameAt, laneAt, laneOrder, positionOf, type LaneView } from "./lanes";

const grabPixels = 7;
const dragPixels = 3;
const newVelocity = .8;
const wheelStep = .05;

interface Drag { index: number; x: number; moved: boolean }
interface Pointer { x: number; y: number; width: number; tolerance: number }

/** Pointer position relative to the lanes, with the hit-grab tolerance in frames. */
function pointer(event: { clientX: number; clientY: number; currentTarget: Element }, view: LaneView): Pointer {
  const rect = event.currentTarget.getBoundingClientRect();
  const width = Math.max(1, rect.width);
  return {
    x: (event.clientX - rect.left) / width,
    y: (event.clientY - rect.top) / Math.max(1, rect.height),
    width, tolerance: grabPixels / width * view.span,
  };
}

/**
 * Four hit lanes over the source spectrogram: click adds or removes a hit,
 * dragging moves it in time or to another lane, the wheel changes its velocity.
 */
export function DrumLanes({ hits, view, frames, image, disabled, onChange }: {
  hits: DrumHit[]; view: LaneView; frames: number; image?: StemSpectrogram; disabled: boolean;
  onChange: (hits: DrumHit[]) => void;
}) {
  const { t } = useI18n();
  const surface = useRef<HTMLDivElement>(null);
  const drag = useRef<Drag>(null);

  const wheel = useEffectEvent((event: WheelEvent) => {
    const target = surface.current;
    if (disabled || !target) return;
    const at = pointer({ clientX: event.clientX, clientY: event.clientY, currentTarget: target }, view);
    const index = hitNear(hits, laneAt(at.y), frameAt(at.x, view), at.tolerance);
    if (index < 0) return;
    event.preventDefault();
    onChange(nudgeVelocity(hits, index, event.deltaY < 0 ? wheelStep : -wheelStep));
  });
  useEffect(() => {
    const target = surface.current;
    if (!target) return;
    const listener = (event: WheelEvent) => wheel(event);
    target.addEventListener("wheel", listener, { passive: false });
    return () => target.removeEventListener("wheel", listener);
  }, []);

  function down(event: PointerEvent<HTMLDivElement>) {
    if (disabled || event.button !== 0 || !event.isPrimary) return;
    const at = pointer(event, view);
    const pad = laneAt(at.y);
    const frame = frameAt(at.x, view);
    const index = hitNear(hits, pad, frame, at.tolerance);
    if (index < 0) {
      onChange(toggleHit(hits, pad, frame, 0, newVelocity));
      return;
    }
    event.currentTarget.setPointerCapture?.(event.pointerId);
    drag.current = { index, x: event.clientX, moved: false };
  }

  function move(event: PointerEvent<HTMLDivElement>) {
    const current = drag.current;
    if (!current || !event.isPrimary) return;
    if (!current.moved && Math.abs(event.clientX - current.x) < dragPixels) return;
    current.moved = true;
    const at = pointer(event, view);
    onChange(moveHit(hits, current.index, laneAt(at.y), frameAt(at.x, view), frames));
  }

  function up(event: PointerEvent<HTMLDivElement>) {
    const current = drag.current;
    drag.current = null;
    if (current && event.isPrimary && !current.moved) onChange(hits.filter((_, index) => index !== current.index));
  }

  const visible = hits.filter(hit => hit.frame >= view.first && hit.frame < view.first + view.span);
  return <div className="drum-lanes">
    <div className="drum-lane-labels" aria-hidden="true">
      {laneOrder.map(pad => <span key={pad}>{t(`drum_pad_${pad}`)}</span>)}
    </div>
    <div className="drum-lane-surface" ref={surface} role="group" aria-label={`${t("drum_lanes")} · ${visible.length} ${t("drum_hits")}`}
      aria-disabled={disabled} onPointerDown={down} onPointerMove={move} onPointerUp={up}
      onLostPointerCapture={() => { drag.current = null; }}>
      {image && <SpectralCanvas image={image} label={t("stem_spectral_image")} />}
      {laneOrder.map((pad, row) => <div key={pad} className="drum-lane" data-pad={pad}
        style={{ top: `${row * 25}%` }} aria-hidden="true" />)}
      {visible.map(hit => <span key={`${hit.pad}-${hit.frame}`} className="drum-hit" data-pad={hit.pad} aria-hidden="true" style={{
        left: `${positionOf(hit.frame, view) * 100}%`,
        top: `${(laneOrder.indexOf(hit.pad) + 1 - hit.velocity) * 25}%`,
        height: `${hit.velocity * 25}%`,
      }} />)}
    </div>
  </div>;
}
