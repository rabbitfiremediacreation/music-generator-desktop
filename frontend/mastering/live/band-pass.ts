/** Seconds that the filter looks ahead, long enough for the fades of the exciter. */
const reachSeconds = .00265;
/** Frequencies at which the filter follows its fades. */
const points = 512;

/** Where a fade begins and ends, in hertz. */
export type Fade = readonly [from: number, to: number];

/** How far a fade has risen at a frequency, from 0 to 1. */
function risen([from, to]: Fade, hertz: number) {
  const share = Math.log2(hertz / from) / Math.log2(to / from);
  return Math.sin(Math.min(1, Math.max(0, share)) * Math.PI / 2) ** 2;
}

/** The live counterpart of src-tauri/src/mastering/exciter/band.rs. It keeps the phase of everything in the band. */
export class BandPass {
  readonly latency: number;
  /** The first half of the filter and its middle. The second half mirrors the first. */
  private readonly taps: Float64Array;
  private readonly left: Float64Array;
  private readonly right: Float64Array;
  private position = 0;

  constructor(low: Fade, high: Fade, rate: number) {
    const reach = this.latency = Math.floor(reachSeconds * rate);
    const passed = Array.from({ length: points }, (_, point) => {
      const share = (point + .5) / points, hertz = share * rate / 2;
      return { share, gain: risen(low, hertz) * (1 - risen(high, hertz)) };
    });
    this.taps = Float64Array.from({ length: reach + 1 }, (_, index) => {
      const distance = index - reach, window = Math.cos(Math.PI * distance / (2 * reach + 2)) ** 2;
      return window / points * passed.reduce((sum, { share, gain }) => sum + gain * Math.cos(Math.PI * share * distance), 0);
    });
    this.left = new Float64Array(2 * (2 * reach + 1));
    this.right = new Float64Array(2 * (2 * reach + 1));
  }

  process(pair: Float64Array) {
    const { taps, left, right, position, latency } = this, length = 2 * latency + 1;
    left[position] = left[position + length] = pair[0];
    right[position] = right[position + length] = pair[1];
    const first = this.position = (position + 1) % length, last = first + length - 1, middle = first + latency;
    let l = left[middle] * taps[latency], r = right[middle] * taps[latency];
    for (let tap = 0; tap < latency; tap++) {
      l += (left[first + tap] + left[last - tap]) * taps[tap];
      r += (right[first + tap] + right[last - tap]) * taps[tap];
    }
    pair[0] = l; pair[1] = r;
  }
}
