import { kWeight, type OutputLevel } from "../output-level";

const lufs = (power: number) => -.691 + 10 * Math.log10(power);
const threshold = 10 ** ((-70 + .691) / 10);

/** K-weight the audible bus before monitor volume. Integrate 400 ms windows every 100 ms.
 * A 0.1 LU histogram bounds memory even when a passage plays all day. */
export class BusMeter {
  private readonly left: (sample: number) => number;
  private readonly right: (sample: number) => number;
  private readonly hop: number;
  private readonly powers = new Float64Array(4);
  private readonly totals = new Float64Array(801);
  private readonly counts = new Uint32Array(801);
  private peakL = 0;
  private peakR = 0;
  private power = 0;
  private frames = 0;
  private hops = 0;
  private sum = 0;
  private blocks = 0;
  private momentary = -Infinity;
  private integrated: number | null = null;

  constructor(rate: number) {
    this.left = kWeight(rate);
    this.right = kWeight(rate);
    this.hop = Math.round(rate / 10);
  }

  add(left: number, right: number) {
    this.peakL = Math.max(this.peakL, Math.abs(left));
    this.peakR = Math.max(this.peakR, Math.abs(right));
    const l = this.left(left), r = this.right(right);
    this.power += l * l + r * r;
    if (++this.frames !== this.hop) return;
    this.powers[this.hops++ % 4] = this.power / this.hop;
    this.frames = this.power = 0;
    const power = (this.powers[0] + this.powers[1] + this.powers[2] + this.powers[3]) / 4;
    this.momentary = lufs(power);
    if (this.hops < 4 || power <= threshold) return;
    const bin = Math.min(800, Math.round((this.momentary + 70) * 10));
    this.totals[bin] += power;
    this.counts[bin]++;
    this.sum += power;
    const gate = Math.max(0, Math.round((lufs(this.sum / ++this.blocks) + 60) * 10));
    let total = 0, count = 0;
    for (let i = gate; i < this.totals.length; i++) {
      total += this.totals[i];
      count += this.counts[i];
    }
    this.integrated = count ? lufs(total / count) : null;
  }

  /** A change of settings starts a new integrated reading but keeps the momentary meter moving. */
  reset() {
    this.totals.fill(0);
    this.counts.fill(0);
    this.sum = this.blocks = this.hops = 0;
    this.power = this.frames = 0;
    this.integrated = null;
  }

  read(): OutputLevel {
    const level = { left: this.peakL, right: this.peakR, loudness: this.momentary, integrated: this.integrated };
    this.peakL = this.peakR = 0;
    return level;
  }
}
