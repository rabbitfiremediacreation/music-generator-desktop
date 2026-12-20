import { defaultMaximizer, type MaximizerMode, type MaximizerSettings } from "../../stems";
import { Bands } from "./dsp-bands";
import { Clipper } from "./dsp-clipper";
import { StereoDelay } from "./dsp-delay";
import { adaptiveRelease } from "./dsp-gain";
import { Limiter, type MaximizerStage } from "./dsp-limiter";
import { Smoothed } from "./dsp-smoothed";

const amplitude = (db: number) => 10 ** (db / 20);
/** Leaves room for what the peak estimate misses below the promised -1 dBTP. */
const ceiling = amplitude(-1.2);
/** Shaped peaks hold more of the highest frequencies, where the peak estimate misses a little more. */
const shapedCeiling = ceiling * amplitude(-.1);
const fadeSeconds = .02;

function stagesFor(mode: MaximizerMode, rate: number): MaximizerStage[] {
  const limiter = (limit: number) => new Limiter(limit, adaptiveRelease(rate), rate);
  switch (mode) {
    case "off": return [];
    case "adaptive": return [limiter(ceiling)];
    case "clip": return [new Clipper(ceiling), limiter(shapedCeiling)];
    case "bands": return [new Bands(ceiling, rate), limiter(ceiling)];
  }
}

/** One algorithm. It delays the original like the mix, so both stay aligned for the comparison. */
class Chain {
  readonly mix = new Float64Array(2);
  readonly original = new Float64Array(2);
  readonly drive = new Smoothed(1);
  share = 0;
  private readonly stages: MaximizerStage[];
  private readonly delay: StereoDelay;
  private waiting: number;

  constructor(readonly mode: MaximizerMode, rate: number) {
    this.stages = stagesFor(mode, rate);
    this.waiting = this.stages.reduce((sum, stage) => sum + stage.latency, 0);
    this.delay = new StereoDelay(this.waiting);
  }

  get gain() { return this.stages.reduce((gain, stage) => gain * stage.gain, 1); }

  process(mix: Float64Array, original: Float64Array, smooth: number, fade: number) {
    this.mix.set(mix);
    this.original.set(original);
    const drive = this.drive.next(smooth);
    this.mix[0] *= drive; this.mix[1] *= drive;
    for (const stage of this.stages) stage.process(this.mix);
    this.delay.process(this.original);
    if (this.waiting > 0) this.waiting--;
    else this.share = Math.min(1, this.share + fade);
  }
}

/** Raises the mix behind the master fader. A newly chosen algorithm fades in once its delay is filled. */
export class DspMaximizer {
  /** The stereo frame of the mix and of the original. `process` exchanges both for delayed ones. */
  readonly mix = new Float64Array(2);
  readonly original = new Float64Array(2);
  gain = 1;
  private settings: MaximizerSettings = defaultMaximizer;
  private chains: Chain[] = [];
  private readonly smooth: number;
  private readonly fade: number;

  constructor(private readonly rate: number) {
    this.smooth = 1 - Math.exp(-1 / (rate * .008));
    this.fade = 1 / (rate * fadeSeconds);
    this.reset();
  }

  configure(settings: MaximizerSettings = defaultMaximizer, instant: boolean) {
    this.settings = settings;
    const current = this.chains[this.chains.length - 1];
    if (instant && current.mode !== settings.mode) this.reset();
    else if (current.mode !== settings.mode) this.chains.push(this.chain());
    else current.drive.set(this.drive, instant);
  }

  /** Start again with the chosen algorithm alone and without any sound in it. */
  reset() {
    const chain = this.chain();
    chain.share = 1;
    this.chains = [chain];
    this.gain = 1;
  }

  process() {
    const { mix, original, chains } = this;
    if (chains.length === 1 && chains[0].mode === "off") { this.gain = 1; return; }
    for (const chain of chains) chain.process(mix, original, this.smooth, this.fade);
    const last = chains[chains.length - 1];
    if (last.share === 1 && chains.length > 1) chains.splice(0, chains.length - 1);
    mix.fill(0);
    original.fill(0);
    this.gain = 0;
    for (const chain of chains) {
      const share = chain === chains[0] ? 1 : chain.share;
      for (let side = 0; side < 2; side++) {
        mix[side] += (chain.mix[side] - mix[side]) * share;
        original[side] += (chain.original[side] - original[side]) * share;
      }
      this.gain += (chain.gain - this.gain) * share;
    }
  }

  private get drive() { return this.settings.mode === "off" ? 1 : amplitude(this.settings.gain_db); }

  private chain() {
    const chain = new Chain(this.settings.mode, this.rate);
    chain.drive.set(this.drive, true);
    return chain;
  }
}
