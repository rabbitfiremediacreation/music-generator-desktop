import { Smoothed } from "../../react/stems/dsp-smoothed";
import { amplitude } from "../../react/stems/dsp-strip";
import { PowerWindow } from "./power-window";

/** Compare the same three seconds on both paths, even when only one is audible.
 * Only turn the louder path down. Never chase silence or feed the correction back into the measurement. */
export class LoudnessMatch {
  private readonly dry: PowerWindow;
  private readonly wet: PowerWindow;
  private readonly dryGain = new Smoothed(1);
  private readonly wetGain = new Smoothed(1);
  private readonly smooth: number;
  private enabled = false;
  private ratio = 1;

  constructor(rate: number) {
    this.dry = new PowerWindow(rate, 30);
    this.wet = new PowerWindow(rate, 30);
    this.smooth = 1 - Math.exp(-1 / (rate * .035));
  }

  configure(enabled: boolean, gain: number, instant: boolean) {
    this.enabled = enabled;
    if (instant) this.ratio = amplitude(gain);
    this.adjust(instant);
  }

  /** Discard the previous passage, keeping the last trim until fresh audio arrives. */
  reset() {
    this.dry.reset();
    this.wet.reset();
  }

  process(original: Float64Array, master: Float64Array) {
    const dry = this.dry.add(original[0], original[1]);
    const wet = this.wet.add(master[0], master[1]);
    if (dry !== undefined && wet !== undefined) this.measure(dry, wet);
    const a = this.dryGain.next(this.smooth), b = this.wetGain.next(this.smooth);
    original[0] *= a;
    original[1] *= a;
    master[0] *= b;
    master[1] *= b;
  }

  /** Exclude a muted plug-in or a tail without a dry counterpart from both windows. */
  private measure(dry: number, wet: number) {
    if (!this.dry.audible || !this.wet.audible) return this.reset();
    this.ratio = Math.sqrt(wet / dry);
    this.adjust(false);
  }

  private adjust(instant: boolean) {
    this.dryGain.set(this.enabled ? Math.min(1, this.ratio) : 1, instant);
    this.wetGain.set(this.enabled ? Math.min(1, 1 / this.ratio) : 1, instant);
  }
}
