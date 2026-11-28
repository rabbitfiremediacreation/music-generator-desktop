import type { DrumPad } from "../../../drums";

export interface LaneView { first: number; span: number }

/** Top to bottom like a spectrogram, so hats sit over their high band and kicks over the low one. */
export const laneOrder: readonly DrumPad[] = ["open_hat", "closed_hat", "snare", "kick"];

/** The lane under a vertical position from 0 (top) to 1 (bottom); outside positions snap to the edge lanes. */
export function laneAt(y: number): DrumPad {
  const row = Math.floor(y * laneOrder.length);
  return laneOrder[Math.max(0, Math.min(laneOrder.length - 1, row))];
}

export function frameAt(x: number, view: LaneView) {
  return Math.round(view.first + x * view.span);
}

export function positionOf(frame: number, view: LaneView) {
  return (frame - view.first) / view.span;
}

/** Fit a window of `span` frames starting near `first` inside a project of `frames`. */
export function clampView(first: number, span: number, frames: number): LaneView {
  const width = Math.min(span, frames);
  return { first: Math.max(0, Math.min(frames - width, Math.round(first))), span: width };
}
