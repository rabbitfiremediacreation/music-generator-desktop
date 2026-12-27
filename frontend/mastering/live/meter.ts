import type { OutputLevel } from "../output-level";
import { PowerWindow, silence } from "./power-window";

const lufs = (power: number) => -.691 + 10 * Math.log10(power);

/** K-weight the audible bus before monitor volume. Integrate 400 ms windows every 100 ms.
 * A 0.1 LU histogram bounds memory even when a passage plays all day. */
export class BusMeter {
  private readonly window: PowerWindow;
  private readonly totals = new Float64Array(801);
  private readonly counts = new Uint32Array(801);
  private peakL = 0;
  private peakR = 0;
  private hops = 0;
  private sum = 0;
  private blocks = 0;
  private momentary = -Infinity;
  private integrated: number | null = null;

  constructor(rate: number) {
    this.window = new PowerWindow(rate, 4);
  }

  add(left: number, right: number) {
    this.peakL = Math.max(this.peakL, Math.abs(left));
    this.peakR = Math.max(this.peakR, Math.abs(right));
    const power = this.window.add(left, right);
    if (power === undefined) return;
    this.momentary = lufs(power);
    if (++this.hops < 4 || power <= silence) return;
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
    this.window.restartHop();
    this.sum = this.blocks = this.hops = 0;
    this.integrated = null;
  }

  read(): OutputLevel {
    const level = { left: this.peakL, right: this.peakR, loudness: this.momentary, integrated: this.integrated };
    this.peakL = this.peakR = 0;
    return level;
  }
}
