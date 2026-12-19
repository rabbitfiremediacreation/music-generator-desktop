import { curvePoints } from "./song-curve";
import { Swell } from "./swell";

export const historyRows = 80;
export const rowsPerSecond = 8;

/** Waves that roll in at a slight angle while no music plays. */
function idleHeight(across: number, row: number): number {
  return .22 + .16 * Math.sin(row * .5 + across * 2.5) + .05 * Math.sin(across * 11 - row * .23);
}

/** Round off the peaks in place, because water has no spikes. */
function smooth(curve: Float32Array): void {
  for (let pass = 0; pass < 8; pass++) {
    let before = curve[0];
    for (let point = 0; point < curve.length; point++) {
      const here = curve[point];
      curve[point] = (before + 2 * here + curve[Math.min(curve.length - 1, point + 1)]) / 4;
      before = here;
    }
  }
}

/**
 * Remembers the frequency curves of the last seconds as rows of a ring buffer. A row is written once, with
 * the peaks since the row before it, and never changes until it has left the picture. Loud moments lift a
 * whole row and fade into the next ones, so every beat becomes the crest of a wave.
 */
export class SongHistory {
  readonly rows = new Uint8Array(curvePoints * historyRows);
  readonly #peaks = new Float32Array(curvePoints);
  readonly #wave = new Float32Array(curvePoints);
  readonly #swell = new Swell();
  #heard = false;
  #newest?: number;

  /** Take in the curve that sounds now, or null without music. Returns true when new rows were written. */
  advance(seconds: number, curve: Float32Array | null): boolean {
    if (curve) {
      this.#heard = true;
      curve.forEach((value, point) => { this.#peaks[point] = Math.max(this.#peaks[point], value); });
    }
    const due = Math.floor(seconds * rowsPerSecond);
    const last = Math.max(this.#newest ?? -Infinity, due - historyRows);
    if (last >= due) return false;
    const lift = this.#newest !== undefined && this.#heard ? this.#swell.lift(this.#peaks) : 0;
    smooth(this.#peaks);
    this.#peaks.forEach((value, point) => { this.#wave[point] += (value - this.#wave[point]) * .6; });
    for (let row = last + 1; row <= due; row++) this.#write(row, lift);
    this.#newest = due;
    this.#peaks.fill(0);
    this.#heard = false;
    return true;
  }

  /** Newest row in the ring buffer, and how far the rows have moved on towards the next one. */
  position(seconds: number): { historyHead: number; historyShift: number } {
    const way = seconds * rowsPerSecond;
    return { historyHead: Math.floor(way) % historyRows, historyShift: way % 1 };
  }

  #write(row: number, lift: number): void {
    const start = row % historyRows * curvePoints;
    for (let point = 0; point < curvePoints; point++) {
      const idle = idleHeight(point / (curvePoints - 1), row);
      this.rows[start + point] = 255 * Math.min(1, lift ? idle * .3 + (.12 + this.#wave[point]) * lift : idle);
    }
  }
}
