import { StereoDelay } from "./dsp-delay";
import { GainCurve, lookahead, steadyRelease } from "./dsp-gain";
import type { MaximizerStage } from "./dsp-limiter";

const crossoversHz = [150, 3500] as const;
/** Low notes need a slower release than cymbals. */
const releasesMs = [150, 80, 40] as const;
const leastGain = .1;

/** Lowers only the range that causes a peak, so a kick leaves voices and cymbals alone. */
export class Bands implements MaximizerStage {
  readonly latency: number;
  gain = 1;
  private readonly low: Split;
  private readonly high: Split;
  private readonly lowDelay: StereoDelay;
  private readonly bands: { part: Float64Array; curve: GainCurve; delay: StereoDelay }[];

  constructor(private readonly ceiling: number, rate: number) {
    this.low = new Split(crossoversHz[0], rate);
    this.high = new Split(crossoversHz[1], rate);
    this.lowDelay = new StereoDelay(this.high.latency);
    const ahead = lookahead(rate);
    this.latency = this.low.latency + this.high.latency + ahead;
    const parts = [this.low.low, this.high.low, this.high.rest];
    this.bands = releasesMs.map((ms, index) => ({
      part: parts[index], curve: new GainCurve(steadyRelease(ms, rate), rate), delay: new StereoDelay(ahead),
    }));
  }

  /** Each part pays for its share of a peak, so the greatest one is lowered most. */
  process(pair: Float64Array) {
    this.low.process(pair);
    this.high.process(this.low.rest);
    this.lowDelay.process(this.low.low);
    const left = this.excess(0), right = this.excess(1);
    pair[0] = pair[1] = 0;
    this.gain = 1;
    for (const { part, curve, delay } of this.bands) {
      const gain = curve.next(Math.min(share(part[0], left), share(part[1], right)));
      delay.process(part);
      pair[0] += part[0] * gain;
      pair[1] += part[1] * gain;
      this.gain = Math.min(this.gain, gain);
    }
  }

  /** How far the sum of the parts exceeds the ceiling, divided by the power of the parts that cause it. */
  private excess(side: number) {
    const [low, mid, high] = this.bands;
    const sum = low.part[side] + mid.part[side] + high.part[side];
    const over = Math.abs(sum) - this.ceiling;
    if (over <= 0) return 0;
    const sign = Math.sign(sum);
    let power = 0;
    for (const { part } of this.bands) power += Math.max(0, part[side] * sign) ** 2;
    return sign * over / power;
  }
}

/** The gain a part is left with when it pays for its share of the excess. */
function share(part: number, excess: number) {
  return excess === 0 ? 1 : Math.max(leastGain, 1 - Math.max(0, part * excess));
}

/** Four averages in a row lose half their power at this share of the rate over their length. */
const halfLength = (frequency: number, rate: number) => Math.floor(.2215 * rate / frequency / 2);

/** Divides a signal at a frequency. Both halves add up to exactly the delayed signal. */
class Split {
  readonly low = new Float64Array(2);
  readonly rest = new Float64Array(2);
  readonly latency: number;
  private readonly averages: Average[];
  private readonly delay: StereoDelay;

  constructor(frequency: number, rate: number) {
    const half = halfLength(frequency, rate);
    this.averages = Array.from({ length: 4 }, () => new Average(2 * half + 1));
    this.latency = 4 * half;
    this.delay = new StereoDelay(this.latency);
  }

  process(pair: Float64Array) {
    this.low.set(pair);
    for (const average of this.averages) average.process(this.low);
    this.rest.set(pair);
    this.delay.process(this.rest);
    this.rest[0] -= this.low[0];
    this.rest[1] -= this.low[1];
  }
}

/** Mean of the last frames. */
export class Average {
  private readonly oldest = new Float64Array(2);
  private readonly frames: StereoDelay;
  private left = 0;
  private right = 0;

  constructor(private readonly length: number) { this.frames = new StereoDelay(length); }

  process(pair: Float64Array) {
    this.oldest.set(pair);
    this.frames.process(this.oldest);
    this.left = this.left + pair[0] - this.oldest[0];
    this.right = this.right + pair[1] - this.oldest[1];
    pair[0] = this.left / this.length;
    pair[1] = this.right / this.length;
  }
}
