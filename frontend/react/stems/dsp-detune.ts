import { oversampleDelay, sincTaps } from "./dsp-oversample";
import type { Pcm } from "./transport-core";

const phases = 64;
/** Filters for the points between two frames. The last one is the first of the next frame. */
const filters = Array.from({ length: phases + 1 }, (_, phase) =>
  sincTaps(tap => tap - (oversampleDelay - 1) - phase / phases));
const searchStride = 4;

/**
 * Shifts the pitch by reading the source slightly faster or slower. Before the reading point is 12 ms off,
 * it fades to the most similar place on the other side, so the timing holds without a delay.
 * The live counterpart of src-tauri/src/stems/dsp/detune.rs.
 */
export class Detune {
  readonly output = new Float64Array(2);
  private readonly span: number;
  private ratio = 1;
  private offset = 0;
  private fadingOffset = 0;
  private fade = 0;

  constructor(rate: number) { this.span = Math.round(rate * .012); }

  get active() { return this.ratio !== 1 || this.offset !== 0 || this.fade > 0; }

  configure(cents: number, instant: boolean) {
    this.ratio = 2 ** (cents / 1200);
    if (instant) this.reset();
  }

  reset() { this.offset = this.fadingOffset = this.fade = 0; }

  /** Calculate the output for a source frame, which then advances by `step`. */
  process(source: Pcm, frame: number, step: number) {
    if (this.fade === 0) this.splice(source, frame);
    const { output, span } = this;
    output[0] = output[1] = 0;
    const fading = this.fade / span;
    this.add(source, frame + this.offset, 1 - fading);
    if (fading) this.add(source, frame + this.fadingOffset, fading);
    const drift = (this.ratio - 1) * step;
    this.offset += drift;
    this.fadingOffset += drift;
    this.fade = Math.max(0, this.fade - step);
  }

  /** Start a crossfade when the reading point is too far off, or back to the source when detuning ends. */
  private splice(source: Pcm, frame: number) {
    const neutral = this.ratio === 1;
    if (neutral ? this.offset === 0 : Math.abs(this.offset) < this.span) return;
    this.fadingOffset = this.offset;
    this.offset += neutral ? -this.offset : this.similarLag(source, Math.floor(frame + this.offset));
    this.fade = this.span;
  }

  /** The jump back over the center after which the source continues most like it does here. */
  private similarLag(source: Pcm, start: number) {
    const { span } = this;
    const direction = -Math.sign(this.offset);
    const closest = (first: number, last: number, stride: number) => {
      let best = first, least = Infinity;
      for (let lag = first; lag <= last; lag += stride) {
        const difference = this.difference(source, start, direction * lag, stride);
        if (difference < least) { least = difference; best = lag; }
      }
      return best;
    };
    const rough = closest(span, 2 * span, searchStride);
    return direction * closest(Math.max(span, rough - searchStride), Math.min(2 * span, rough + searchStride), 1);
  }

  private difference({ left, right }: Pcm, start: number, lag: number, stride: number) {
    let sum = 0;
    for (let frame = start; frame < start + this.span; frame += stride) {
      const l = (left[frame] ?? 0) - (left[frame + lag] ?? 0);
      const r = (right[frame] ?? 0) - (right[frame + lag] ?? 0);
      sum += l * l + r * r;
    }
    return sum;
  }

  /** Add the source at a position between its frames. */
  private add({ left, right }: Pcm, position: number, gain: number) {
    const frame = Math.floor(position);
    const point = (position - frame) * phases;
    const phase = Math.floor(point);
    const fraction = point - phase;
    const current = filters[phase], next = filters[phase + 1];
    const start = frame - (oversampleDelay - 1);
    let l = 0, r = 0;
    for (let tap = 0; tap < current.length; tap++) {
      const weight = current[tap] + (next[tap] - current[tap]) * fraction;
      l += (left[start + tap] ?? 0) * weight;
      r += (right[start + tap] ?? 0) * weight;
    }
    this.output[0] += l * gain;
    this.output[1] += r * gain;
  }
}
