/** The live counterpart of src-tauri/src/mastering/gain.rs. Both must calculate the same gain. */
const lookaheadMs = 5;

/** How many frames the gain needs to reach a peak in time. */
export const lookahead = (rate: number) => Math.round(rate * lookaheadMs / 1000);

/** Share of the distance that a one-pole filter covers per frame. */
const step = (ms: number, rate: number) => 1 - Math.exp(-1000 / (ms * rate));

/** How the gain returns to one. */
export type Release = (held: number, envelope: number) => number;

export function steadyRelease(ms: number, rate: number): Release {
  const share = step(ms, rate);
  return (held, envelope) => Math.min(held, envelope + (1 - envelope) * share);
}

/** Fast after a single peak, slow while one peak follows the other. */
export function adaptiveRelease(rate: number): Release {
  const fast = step(25, rate), fall = step(150, rate), rise = step(300, rate);
  let sustained = 1;
  return (held, envelope) => {
    sustained += (held - sustained) * (held < sustained ? fall : rise);
    return Math.min(held, envelope + (1 - envelope) * fast, sustained);
  };
}

/** Averages the held gain over the lookahead so that it reaches its minimum together with the peak. */
export class GainCurve {
  private readonly minimum: SlidingMinimum;
  private readonly ramp: Float64Array;
  private position = 0;
  private sum: number;
  private envelope = 1;

  constructor(private readonly release: Release, rate: number) {
    const frames = lookahead(rate);
    this.minimum = new SlidingMinimum(frames + 2);
    this.ramp = new Float64Array(frames).fill(1);
    this.sum = frames;
  }

  /** Add the gain wanted now and return the gain for the frame `lookahead` frames ago. */
  next(wanted: number) {
    this.envelope = this.release(this.minimum.add(wanted), this.envelope);
    this.sum += this.envelope;
    this.sum -= this.ramp[this.position];
    this.ramp[this.position] = this.envelope;
    this.position = (this.position + 1) % this.ramp.length;
    return this.sum / this.ramp.length;
  }
}

/** Smallest of the last `width` values in constant time per value. */
export class SlidingMinimum {
  private readonly values: Float64Array;
  private readonly ages: Float64Array;
  private first = 0;
  private count = 0;
  private index = 0;

  constructor(private readonly width: number) {
    this.values = new Float64Array(width + 1);
    this.ages = new Float64Array(width + 1);
  }

  add(value: number) {
    const size = this.values.length;
    while (this.count && this.values[(this.first + this.count - 1) % size] >= value) this.count--;
    const last = (this.first + this.count++) % size;
    this.values[last] = value;
    this.ages[last] = this.index++;
    if (this.ages[this.first] + this.width < this.index) {
      this.first = (this.first + 1) % size;
      this.count--;
    }
    return this.values[this.first];
  }
}
