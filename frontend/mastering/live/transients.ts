import { SlidingMinimum } from "../../react/stems/dsp-gain";
import { amplitude } from "../../react/stems/dsp-strip";
import { NEUTRAL_TRANSIENTS } from "../limits";

/** Match the held peak and the two envelopes in mastering/transients.rs. */
export class Transients {
  amounts = NEUTRAL_TRANSIENTS;
  private readonly held: SlidingMinimum;
  private readonly follow: number;
  private readonly fall: number;
  private readonly smooth: number;
  private onset = 0;
  private decay = 0;
  private gain = 0;

  constructor(rate: number) {
    const step = (ms: number) => 1 - Math.exp(-1000 / (ms * rate));
    this.held = new SlidingMinimum(Math.round(.020 * rate));
    this.follow = step(15);
    this.fall = step(150);
    this.smooth = step(1);
  }

  process(pair: Float64Array) {
    const peak = -this.held.add(-Math.max(Math.abs(pair[0]), Math.abs(pair[1])));
    this.onset += (peak - this.onset) * this.follow;
    const fading = Math.max(peak, this.decay + (peak - this.decay) * this.fall);
    this.decay = peak < 1e-6 ? peak : fading + (peak - fading) * share(peak, this.onset, 1);
    const target = this.amounts.attack * share(peak, this.onset, 0) + this.amounts.sustain * share(this.decay, peak, 0);
    this.gain += (target - this.gain) * this.smooth;
    const gain = amplitude(this.gain);
    pair[0] *= gain;
    pair[1] *= gain;
  }
}

function share(value: number, ref: number, from: number) {
  const db = 20 * Math.log10(Math.max(1e-6, value) / Math.max(1e-6, ref));
  return Math.max(0, Math.min(1, (db - from) / (6 - from)));
}
