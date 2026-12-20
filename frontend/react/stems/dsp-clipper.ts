import { StereoDelay } from "./dsp-delay";
import type { MaximizerStage } from "./dsp-limiter";
import { Decimator, Interpolator, oversampleDelay } from "./dsp-oversample";

/** Enough oversampling for the harmonics of soft shaping. */
const phases = 4;
/** The curve starts to bend this far below the ceiling. */
const knee = 10 ** (-3 / 20);
/** Higher peaks are left to the limiter, because shaping them would be heard as distortion. */
const least = 10 ** (-4 / 20);

/** Rounds off short peaks instead of lowering everything around them, so a hit keeps its attack. */
export class Clipper implements MaximizerStage {
  readonly latency = 2 * oversampleDelay;
  gain = 1;
  private readonly between = new Interpolator(phases);
  private readonly samples = new Decimator(phases);
  private readonly delay = new StereoDelay(this.latency);
  private readonly knee: number;
  private readonly room: number;

  constructor(ceiling: number) {
    this.knee = ceiling * knee;
    this.room = ceiling - this.knee;
  }

  /** Only what the curve removes passes the filters. Everything below the knee stays untouched. */
  process(pair: Float64Array) {
    const { points } = this.between;
    this.between.add(pair);
    this.gain = 1;
    for (let index = 0; index < points.length; index++) points[index] = this.removed(points[index]);
    this.samples.add(points);
    this.delay.process(pair);
    pair[0] -= this.samples.output[0];
    pair[1] -= this.samples.output[1];
  }

  /** The part of a point that bends away from it. */
  private removed(point: number) {
    const level = Math.abs(point);
    if (level <= this.knee) return 0;
    const bent = Math.max(this.knee + this.room * Math.tanh((level - this.knee) / this.room), level * least);
    this.gain = Math.min(this.gain, bent / level);
    return Math.sign(point) * (level - bent);
  }
}
