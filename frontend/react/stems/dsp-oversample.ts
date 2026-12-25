/** The live counterpart of src-tauri/src/mastering/oversample.rs. Both must use the same filters. */
const taps = 64;
/** Frames that each direction needs. */
export const oversampleDelay = taps / 2;

/** Hann-windowed sinc at the given distances from its middle, with a sum of one. */
export function sincTaps(distanceOf: (tap: number) => number) {
  const values = Array.from({ length: taps }, (_, tap) => {
    const distance = distanceOf(tap);
    if (distance === 0) return 1;
    if (Math.abs(distance) >= oversampleDelay) return 0;
    const window = Math.cos(Math.PI * distance / taps) ** 2;
    return Math.sin(Math.PI * distance) / (Math.PI * distance) * window;
  });
  const sum = values.reduce((total, value) => total + value, 0);
  return values.map(value => value / sum);
}

/** Interpolates the points after every frame. The long filter also follows peaks over several alternating samples. */
export class Interpolator {
  /** The points of the left channel, followed by those of the right channel. */
  readonly points: Float64Array;
  private readonly filters: Float32Array[];
  private readonly left = new Float32Array(2 * taps);
  private readonly right = new Float32Array(2 * taps);
  private position = 0;

  constructor(private readonly phases: number) {
    this.points = new Float64Array(2 * phases);
    this.filters = Array.from({ length: phases }, (_, phase) =>
      Float32Array.from(sincTaps(tap => tap - (taps - 1 - oversampleDelay) - phase / phases)));
  }

  /** Fill the points between the frame `oversampleDelay` frames ago and its successor. */
  add(pair: Float64Array) {
    const { left, right, position } = this;
    left[position] = left[position + taps] = pair[0];
    right[position] = right[position + taps] = pair[1];
    const start = this.position = (position + 1) % taps;
    for (let phase = 0; phase < this.phases; phase++) {
      const filter = this.filters[phase];
      let l = 0, r = 0;
      for (let tap = 0; tap < taps; tap++) {
        l += left[start + tap] * filter[tap];
        r += right[start + tap] * filter[tap];
      }
      this.points[phase] = l;
      this.points[this.phases + phase] = r;
    }
  }
}

/** Removes everything above the range of the samples from interpolated points and returns samples. */
export class Decimator {
  readonly output = new Float64Array(2);
  private readonly filter: Float32Array;
  private readonly left: Float32Array;
  private readonly right: Float32Array;
  private position = 0;
  private silent = taps;

  constructor(private readonly phases: number) {
    const filters = Array.from({ length: phases }, (_, phase) =>
      sincTaps(tap => taps - 1 - oversampleDelay - tap - phase / phases));
    this.filter = Float32Array.from({ length: taps * phases }, (_, index) =>
      filters[index % phases][Math.floor(index / phases)] / phases);
    this.left = new Float32Array(2 * taps * phases);
    this.right = new Float32Array(2 * taps * phases);
  }

  /** Calculate the frame `oversampleDelay` frames before the added points. Silence costs nothing. */
  add(points: Float64Array) {
    const { left, right, filter, phases, output } = this, size = taps * phases;
    let sounds = false;
    for (let phase = 0; phase < phases; phase++) {
      const index = this.position * phases + phase;
      left[index] = left[index + size] = points[phase];
      right[index] = right[index + size] = points[phases + phase];
      sounds ||= points[phase] !== 0 || points[phases + phase] !== 0;
    }
    this.position = (this.position + 1) % taps;
    this.silent = sounds ? 0 : this.silent + 1;
    output[0] = output[1] = 0;
    if (this.silent >= taps) return;
    const start = this.position * phases;
    for (let index = 0; index < size; index++) {
      output[0] += left[start + index] * filter[index];
      output[1] += right[start + index] * filter[index];
    }
  }
}
