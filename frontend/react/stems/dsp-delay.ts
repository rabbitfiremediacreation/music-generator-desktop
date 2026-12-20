/** Exchanges every stereo frame for the one a fixed number of frames ago. */
export class StereoDelay {
  private readonly left: Float64Array;
  private readonly right: Float64Array;
  private position = 0;

  constructor(readonly frames: number) {
    this.left = new Float64Array(frames);
    this.right = new Float64Array(frames);
  }

  process(pair: Float64Array) {
    if (!this.frames) return;
    const left = this.left[this.position], right = this.right[this.position];
    this.left[this.position] = pair[0];
    this.right[this.position] = pair[1];
    pair[0] = left; pair[1] = right;
    this.position = (this.position + 1) % this.frames;
  }
}
