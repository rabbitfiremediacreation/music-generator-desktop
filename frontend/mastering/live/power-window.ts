import { kWeight } from "../output-level";

export const silence = 10 ** ((-70 + .691) / 10);

/** Stereo K-weighted mean square, updated in 100 ms hops without allocating on the audio thread. */
export class PowerWindow {
  private readonly left: (sample: number) => number;
  private readonly right: (sample: number) => number;
  private readonly hop: number;
  private readonly powers: Float64Array;
  private frames = 0;
  private power = 0;
  private hops = 0;
  private signal = false;
  audible = false;

  constructor(rate: number, hops: number) {
    this.left = kWeight(rate);
    this.right = kWeight(rate);
    this.hop = Math.round(rate / 10);
    this.powers = new Float64Array(hops);
  }

  add(left: number, right: number) {
    this.signal ||= left !== 0 || right !== 0;
    const l = this.left(left), r = this.right(right);
    this.power += l * l + r * r;
    if (++this.frames !== this.hop) return;
    const power = this.power / this.hop;
    this.audible = this.signal && power > silence;
    this.signal = false;
    this.powers[this.hops++ % this.powers.length] = power;
    this.frames = this.power = 0;
    let total = 0;
    for (let i = 0; i < this.powers.length; i++) total += this.powers[i];
    return total / this.powers.length;
  }

  restartHop() {
    this.audible = this.signal = false;
    this.frames = this.power = 0;
  }

  reset() {
    this.restartHop();
    this.hops = 0;
    this.powers.fill(0);
  }
}
