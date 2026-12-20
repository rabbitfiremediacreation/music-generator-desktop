/** Exchanges every stereo frame for the one `length` frames ago. The delay can start shorter than `frames` and grow. */
export class StereoDelay {
  private readonly left: Float64Array;
  private readonly right: Float64Array;
  private position = 0;

  constructor(readonly frames: number, public length = frames) {
    this.left = new Float64Array(frames);
    this.right = new Float64Array(frames);
  }

  process(pair: Float64Array) {
    if (!this.length) return;
    const past = (this.position + this.frames - this.length) % this.frames;
    const left = this.left[past], right = this.right[past];
    this.store(pair);
    pair[0] = left; pair[1] = right;
  }

  /** Take in a frame without giving one back, so the delay grows by one frame. */
  extend(pair: Float64Array) {
    this.store(pair);
    this.length++;
  }

  private store(pair: Float64Array) {
    this.left[this.position] = pair[0];
    this.right[this.position] = pair[1];
    this.position = (this.position + 1) % this.frames;
  }
}
