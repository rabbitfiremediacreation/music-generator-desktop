import { equalizer, StereoFilter } from "../../react/stems/dsp-filters";
import { Smoothed } from "../../react/stems/dsp-smoothed";
import { MASTER_TRACKS } from "../types";
import { Channel } from "./channel";
import type { LiveSettings } from "./types";

/** Recombine as in mastering/tracks.rs. Only the difference made by each strip is added
 * to the recording. The audio outside the separation's bandwidth stays in the mix. */
export class MasterBus {
  private readonly strips: Channel[];
  private readonly bus: Channel;
  private readonly cutoff = [new StereoFilter(), new StereoFilter()];
  private readonly width = new StereoFilter();
  private readonly highs = new StereoFilter();
  private readonly side = new Float64Array(2);
  private readonly stereo = new Smoothed(1);
  private readonly monoHighs = new Smoothed(0);
  private readonly narrow = new Smoothed(0);
  private readonly pair = new Float64Array(2);
  private readonly smooth: number;
  readonly peaks = MASTER_TRACKS.flatMap(() => [0, 0]);

  constructor(private rate: number) {
    this.smooth = 1 - Math.exp(-1 / (rate * .008));
    this.bus = new Channel(rate);
    this.strips = MASTER_TRACKS.map(role => new Channel(rate, role));
    this.highs.configure(equalizer("lowpass", 5000, 0, rate), true);
    this.cutoff.forEach(filter => filter.configure(equalizer("lowpass", 16000, 0, rate), true));
  }

  get delay() { return this.bus.delay; }

  configure(settings: LiveSettings, instant: boolean) {
    this.bus.configure(settings, instant);
    this.strips.forEach(strip => strip.configure(settings, instant));
    const tiktok = settings.options.tiktok ?? "off";
    this.width.configure(equalizer("high", 250, tiktok === "off" ? settings.plan.width : 0, this.rate), instant);
    this.stereo.set(tiktok === "mono" ? 0 : 1, instant);
    this.monoHighs.set(tiktok === "mono_highs" ? 1 : 0, instant);
    this.narrow.set(tiktok !== "off" && this.rate * .45 > 16000 ? 1 : 0, instant);
  }

  process(mix: Float64Array, inputs: Float32Array[][], frame: number) {
    const pair = this.pair;
    for (let i = 0; i < this.strips.length; i++) {
      const input = inputs[i + 1];
      if (!input?.[0]) continue;
      const left = input[0][frame], right = (input[1] ?? input[0])[frame];
      pair[0] = left;
      pair[1] = right;
      this.strips[i].process(pair);
      mix[0] += pair[0] - left;
      mix[1] += pair[1] - right;
      this.peaks[2 * i] = Math.max(this.peaks[2 * i], Math.abs(pair[0]));
      this.peaks[2 * i + 1] = Math.max(this.peaks[2 * i + 1], Math.abs(pair[1]));
    }
    this.bus.process(mix);
    const narrow = this.narrow.next(this.smooth);
    pair.set(mix);
    this.cutoff[0].process(pair, this.smooth);
    this.cutoff[1].process(pair, this.smooth);
    const left = mix[0] + (pair[0] - mix[0]) * narrow;
    const right = mix[1] + (pair[1] - mix[1]) * narrow;
    const mid = (left + right) / 2;
    this.side[0] = (left - right) / 2;
    this.width.process(this.side, this.smooth);
    const wide = this.side[0];
    this.highs.process(this.side, this.smooth);
    const side = (wide + (this.side[0] - wide) * this.monoHighs.next(this.smooth)) * this.stereo.next(this.smooth);
    mix[0] = mid + side;
    mix[1] = mid - side;
  }
}
