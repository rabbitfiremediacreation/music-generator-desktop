import { defaultMaximizer, type MaximizerMode, type MaximizerSettings } from "../../stems";
import { Bands } from "./dsp-bands";
import { Clipper } from "./dsp-clipper";
import { StereoDelay } from "./dsp-delay";
import { adaptiveRelease, steadyRelease } from "./dsp-gain";
import { Limiter, type MaximizerStage } from "./dsp-limiter";
import { Smoothed } from "./dsp-smoothed";

const amplitude = (db: number) => 10 ** (db / 20);
/** Leaves room for what the peak estimate misses below the promised -1 dBTP. */
const ceiling = amplitude(-1.2);
/** Shaped peaks hold more of the highest frequencies, where the peak estimate misses a little more. */
const shapedCeiling = ceiling * amplitude(-.1);
const fadeSeconds = .02;
const algorithms = ["adaptive", "clip", "bands"] as const;

function stagesFor(mode: MaximizerMode, rate: number, mastering = false): MaximizerStage[] {
  const limiter = (limit: number) => new Limiter(limit, adaptiveRelease(rate), rate);
  switch (mode) {
    case "off": return mastering ? [new Limiter(ceiling, steadyRelease(120, rate), rate)] : [];
    case "adaptive": return [limiter(ceiling)];
    case "clip": return [new Clipper(ceiling), limiter(shapedCeiling)];
    case "bands": return [new Bands(ceiling, rate), limiter(ceiling)];
  }
}

const latencyOf = (stages: MaximizerStage[]) => stages.reduce((sum, stage) => sum + stage.latency, 0);

/** One algorithm, held back until it is as late as the slowest one. Without an algorithm this delay may still have to grow. */
class Chain {
  readonly mix = new Float64Array(2);
  readonly drive = new Smoothed(1);
  share = 0;
  private readonly stages: MaximizerStage[];
  private readonly rest: StereoDelay;
  private waiting: number;

  constructor(readonly mode: MaximizerMode, rate: number, latency: number, delayed: boolean, mastering: boolean) {
    this.stages = stagesFor(mode, rate, mastering);
    const rest = latency - latencyOf(this.stages);
    this.rest = new StereoDelay(rest, delayed ? rest : 0);
    this.waiting = latency;
  }

  get gain() { return this.stages.reduce((gain, stage) => gain * stage.gain, 1); }

  process(mix: Float64Array, smooth: number, fade: number) {
    this.mix.set(mix);
    const drive = this.drive.next(smooth);
    this.mix[0] *= drive; this.mix[1] *= drive;
    for (const stage of this.stages) stage.process(this.mix);
    this.rest.process(this.mix);
    if (this.waiting > 0) this.waiting--;
    else this.share = Math.min(1, this.share + fade);
  }

  /** Take in a frame without giving one back. */
  extend(mix: Float64Array) { this.rest.extend(mix); }
}

/**
 * Raises the mix behind the master fader. A newly chosen algorithm fades in once its delay is filled.
 * All algorithms and the original for the comparison share one delay, so nothing cancels out during a fade.
 * The stem mixer bypasses the limiter when off. Mastering always keeps a limiter and a fixed delay.
 */
export class DspMaximizer {
  /** The stereo frame of the mix and of the original. `process` exchanges both for delayed ones. */
  readonly mix = new Float64Array(2);
  readonly original = new Float64Array(2);
  gain = 1;
  private settings: MaximizerSettings = defaultMaximizer;
  private chains: Chain[] = [];
  private past!: StereoDelay;
  private extending = false;
  private readonly latency: number;
  private readonly smooth: number;
  private readonly fade: number;

  constructor(private readonly rate: number, private readonly mastering = false) {
    this.latency = Math.max(...algorithms.map(mode => latencyOf(stagesFor(mode, rate))));
    this.smooth = 1 - Math.exp(-1 / (rate * .008));
    this.fade = 1 / (rate * fadeSeconds);
    this.reset();
  }

  /** How many frames of the mix are still on their way. */
  get delay() { return this.past.length; }

  configure(settings: MaximizerSettings = defaultMaximizer, instant: boolean) {
    this.settings = settings;
    const current = this.chains[this.chains.length - 1];
    if (instant && current.mode !== settings.mode) this.reset();
    else if (current.mode !== settings.mode) this.chains.push(this.chain(true));
    else current.drive.set(this.drive, instant);
  }

  /** Start again with the chosen algorithm alone and without any sound in it. */
  reset() {
    const delayed = this.mastering || this.settings.mode !== "off", chain = this.chain(delayed);
    chain.share = 1;
    this.chains = [chain];
    this.past = new StereoDelay(this.latency, delayed ? this.latency : 0);
    this.gain = 1;
  }

  /**
   * Returns false if it needs another frame before it can give one back. While the delay grows, this happens
   * for every second frame, so the sound goes on without a gap or a jump.
   */
  process(): boolean {
    const { mix, original, chains, past } = this;
    if (chains.length === 1 && !past.length) { this.gain = 1; return true; }
    const growing = past.length < this.latency;
    this.extending = growing && !this.extending;
    if (this.extending) past.extend(original);
    else past.process(original);
    for (const chain of chains) {
      if (this.extending && chain === chains[0]) chain.extend(mix);
      else chain.process(mix, this.smooth, growing ? 0 : this.fade);
    }
    if (this.extending) return false;
    this.blend();
    return true;
  }

  /** Fade from each algorithm to the one chosen after it, and forget the ones that are no longer heard. */
  private blend() {
    const { mix, chains } = this;
    if (chains.length > 1 && chains[chains.length - 1].share === 1) chains.splice(0, chains.length - 1);
    mix.fill(0);
    this.gain = 0;
    for (const chain of chains) {
      const share = chain === chains[0] ? 1 : chain.share;
      for (let side = 0; side < 2; side++) mix[side] += (chain.mix[side] - mix[side]) * share;
      this.gain += (chain.gain - this.gain) * share;
    }
  }

  private get drive() { return this.settings.mode === "off" && !this.mastering ? 1 : amplitude(this.settings.gain_db); }

  private chain(delayed: boolean) {
    const chain = new Chain(this.settings.mode, this.rate, this.latency, delayed, this.mastering);
    chain.drive.set(this.drive, true);
    return chain;
  }
}
