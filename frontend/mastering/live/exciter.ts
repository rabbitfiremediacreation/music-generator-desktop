import { Average } from "../../react/stems/dsp-bands";
import { StereoDelay } from "../../react/stems/dsp-delay";
import { Decimator, Interpolator, oversampleDelay } from "../../react/stems/dsp-oversample";
import { Smoothed } from "../../react/stems/dsp-smoothed";
import { BandPass } from "./band-pass";

const phases = 8;
const windowSeconds = .025;
const floor = 1e-4;
const drive = 1.2, bias = .35, input = .63;
const rest = Math.tanh(drive * bias);

/** The live counterpart of src-tauri/src/mastering/exciter.rs. Off, it only delays, so its delay never changes. */
export class Exciter {
  readonly delay: number;
  private readonly source: BandPass;
  private readonly waiting: StereoDelay;
  private readonly level: Average[];
  private readonly points = new Interpolator(phases);
  private readonly samples = new Decimator(phases);
  private readonly levels = new StereoDelay(2 * oversampleDelay);
  private readonly harmonics: BandPass;
  private readonly dry: StereoDelay;
  private readonly gain = new Smoothed(0);
  private readonly added = new Float64Array(2);
  private readonly power = new Float64Array(2);
  private on = false;
  /** Frames until the filters hold nothing from before the exciter was switched on. */
  private settling = 0;

  constructor(rate: number) {
    const window = Math.round(windowSeconds * rate);
    this.source = new BandPass([2000, 2800], [7500, 9000], rate);
    this.harmonics = new BandPass([4800, 6200], [18500, 20000], rate);
    this.waiting = new StereoDelay(window - 1);
    this.level = [new Average(window), new Average(window)];
    this.delay = this.source.latency + window - 1 + 2 * oversampleDelay + this.harmonics.latency;
    this.dry = new StereoDelay(this.delay);
  }

  /** `gain` comes from the plan of the master. Zero switches the exciter off. */
  configure(gain: number, instant: boolean) {
    if (gain && !this.gain.value && !instant) this.settling = this.delay;
    this.on = gain > 0;
    this.gain.set(gain, instant);
  }

  process(pair: Float64Array, smooth: number) {
    const { added } = this, active = this.on || this.gain.value > 0;
    added.set(pair);
    this.dry.process(pair);
    if (!active) return;
    this.excite(added);
    if (this.settling) { this.settling--; return; }
    const gain = this.gain.next(smooth);
    pair[0] += gain * added[0];
    pair[1] += gain * added[1];
  }

  /** Exchange a frame for the harmonics of the one `delay` frames ago. */
  private excite(pair: Float64Array) {
    const { power, points: { points } } = this;
    this.source.process(pair);
    power[0] = pair[0] ** 2; power[1] = pair[1] ** 2;
    for (const average of this.level) average.process(power);
    power[0] = Math.sqrt(Math.max(0, power[0])) + floor;
    power[1] = Math.sqrt(Math.max(0, power[1])) + floor;
    this.waiting.process(pair);
    pair[0] /= power[0]; pair[1] /= power[1];
    this.points.add(pair);
    for (let index = 0; index < points.length; index++) {
      points[index] = Math.tanh(drive * (points[index] + bias)) - rest - input * points[index];
    }
    this.samples.add(points);
    this.levels.process(power);
    pair[0] = this.samples.output[0] * power[0];
    pair[1] = this.samples.output[1] * power[1];
    this.harmonics.process(pair);
  }
}
