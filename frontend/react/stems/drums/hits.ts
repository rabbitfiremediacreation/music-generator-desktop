import type { DrumHit, DrumPad } from "../../../drums";

const quietest = .05;

/** Index of the hit in `pad`'s lane closest to `frame` within `tolerance` frames, or -1. */
export function hitNear(hits: readonly DrumHit[], pad: DrumPad, frame: number, tolerance: number) {
  let found = -1;
  let distance = tolerance;
  hits.forEach((hit, index) => {
    const gap = Math.abs(hit.frame - frame);
    if (hit.pad === pad && gap <= distance) {
      found = index;
      distance = gap;
    }
  });
  return found;
}

/** Remove the nearby hit of `pad`, or add one at `frame` when the lane is free there. */
export function toggleHit(hits: readonly DrumHit[], pad: DrumPad, frame: number, tolerance: number, velocity: number) {
  const index = hitNear(hits, pad, frame, tolerance);
  return index < 0 ? [...hits, { pad, frame, velocity }] : hits.filter((_, other) => other !== index);
}

/** Move one hit to `pad` at `frame`, clamped to the project's `frames`. */
export function moveHit(hits: readonly DrumHit[], index: number, pad: DrumPad, frame: number, frames: number) {
  const clamped = Math.max(0, Math.min(frames - 1, Math.round(frame)));
  return hits.map((hit, other) => other === index ? { ...hit, pad, frame: clamped } : hit);
}

/** Change one hit's velocity by `delta`, keeping it between barely audible and full. */
export function nudgeVelocity(hits: readonly DrumHit[], index: number, delta: number) {
  return hits.map((hit, other) => other === index
    ? { ...hit, velocity: Math.max(quietest, Math.min(1, Math.round((hit.velocity + delta) * 100) / 100)) }
    : hit);
}

/**
 * Lanes whose detection depends on `pad`'s sensitivity: snares mask coinciding hats,
 * and both hat values steer the shared open/closed split.
 */
export function padsAffectedBy(pad: DrumPad): DrumPad[] {
  switch (pad) {
    case "kick": return ["kick"];
    case "snare": return ["snare", "closed_hat", "open_hat"];
    default: return ["closed_hat", "open_hat"];
  }
}

/** Swap in freshly detected hits for `pads` and keep every other lane as edited. */
export function replaceLanes(hits: readonly DrumHit[], detected: readonly DrumHit[], pads: readonly DrumPad[]) {
  return [...hits.filter(hit => !pads.includes(hit.pad)), ...detected.filter(hit => pads.includes(hit.pad))];
}
