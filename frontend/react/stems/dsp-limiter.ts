import { StereoDelay } from "./dsp-delay";
import { GainCurve, lookahead, type Release } from "./dsp-gain";
import { Interpolator, oversampleDelay } from "./dsp-oversample";

/** One step of the maximizer. It replaces every frame with its result from `latency` frames ago. */
export interface MaximizerStage {
  readonly latency: number;
  /** The gain that was last left over for peaks. */
  readonly gain: number;
  process(pair: Float64Array): void;
}

/** Stereo-linked true-peak limiter that lowers the gain before a peak arrives. */
export class Limiter implements MaximizerStage {
  readonly latency: number;
  gain = 1;
  private readonly between = new Interpolator(8);
  private readonly delay: StereoDelay;
  private readonly curve: GainCurve;

  constructor(private readonly ceiling: number, release: Release, rate: number) {
    this.latency = lookahead(rate) + oversampleDelay;
    this.delay = new StereoDelay(this.latency);
    this.curve = new GainCurve(release, rate);
  }

  process(pair: Float64Array) {
    this.between.add(pair);
    let peak = this.ceiling;
    for (const point of this.between.points) peak = Math.max(peak, Math.abs(point));
    this.gain = this.curve.next(this.ceiling / peak);
    this.delay.process(pair);
    pair[0] *= this.gain; pair[1] *= this.gain;
  }
}
