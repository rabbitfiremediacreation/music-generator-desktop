import { StereoDelay } from "../../react/stems/dsp-delay";
import { DspMaximizer } from "../../react/stems/dsp-maximizer";
import { Smoothed } from "../../react/stems/dsp-smoothed";
import { amplitude } from "../../react/stems/dsp-strip";
import { MasterBus } from "./bus";
import { fadeGain } from "./fade-out";
import { InsertBuffer, insertDelay, type InsertCommand, type InsertMessage, type InsertSpec, type Transport } from "./insert";
import { LoudnessMatch } from "./loudness-match";
import { BusMeter } from "./meter";
import type { LiveMeters, LiveSettings } from "./types";

/** Both versions share one clock, including the latency of the bus, the insert and the limiter. */
export class MasterProcessor {
  private readonly bus: MasterBus;
  private readonly meter: BusMeter;
  private readonly match: LoudnessMatch;
  private readonly limiter: DspMaximizer;
  private readonly past: StereoDelay;
  private readonly wet = new Smoothed(1);
  private readonly trim = new Smoothed(1);
  private readonly ending = new Smoothed(1);
  private readonly fade: number;
  private readonly interval: number;
  private ready = false;
  private tracks = false;
  private end = 0;
  private fadeOut = 0;
  private frames = 0;
  private spec?: InsertSpec;
  private insert?: InsertBuffer;
  private epoch = 0;
  private clock: Transport = { at: Infinity, offset: 0, loopStart: 0, loopEnd: 0 };

  constructor(private rate: number, private send?: (block: InsertMessage) => void) {
    this.bus = new MasterBus(rate);
    this.past = new StereoDelay(this.bus.delay);
    this.meter = new BusMeter(rate);
    this.match = new LoudnessMatch(rate);
    this.limiter = new DspMaximizer(rate, true);
    this.fade = 1 - Math.exp(-1 / (rate * .004));
    this.interval = Math.round(rate / 25);
  }

  get delay() { return this.bus.delay + this.limiter.delay; }

  configure(settings: LiveSettings) {
    const { options, plan, original } = settings;
    const trim = plan.ceiling + 1.2;
    this.bus.configure(settings, !this.ready);
    this.limiter.configure({ mode: options.maximizer, gain_db: plan.gain - trim }, !this.ready);
    this.trim.set(amplitude(trim), !this.ready);
    this.match.configure(settings.matchLoudness, plan.gain, !this.ready);
    this.wet.set(original ? 0 : 1, !this.ready);
    this.tracks = options.tracks;
    this.end = settings.recordings.end * this.rate;
    this.fadeOut = Math.min(this.end, (options.fade_out ?? 0) * this.rate);
    this.meter.reset();
    this.ready = true;
  }

  command(message: InsertCommand) {
    if ("audio" in message) return this.insert?.receive(message);
    if ("transport" in message) this.clock = message.transport;
    else this.spec = message.insert ?? undefined;
    this.match.reset();
    if (!this.spec && !this.insert) return;
    this.insert = this.spec && this.send ? new InsertBuffer(this.rate, this.spec, ++this.epoch, this.send) : undefined;
    this.limiter.reset();
    this.meter.reset();
  }

  /** The position in the song that was sent at the context sample `now`, in samples. */
  private position(now: number) {
    const { at, offset, loopStart, loopEnd } = this.clock, time = offset + now - at;
    return loopEnd > loopStart && time >= loopEnd ? loopStart + (time - loopStart) % (loopEnd - loopStart) : time;
  }

  /** Follow the fade-out at the end of the song. Keep its gain until a new position is heard. */
  private fadeEnding(now: number) {
    if (now >= this.clock.at) this.ending.set(this.fadeOut ? fadeGain(this.position(now), this.end, this.fadeOut) : 1, false);
    return this.ending.next(this.fade);
  }

  /** One render quantum. Never wait for the UI, the desktop bridge or a plug-in here. */
  render(inputs: Float32Array[][], left: Float32Array, right: Float32Array, frame = 0): LiveMeters | undefined {
    if (!this.ready) return;
    const { mix, original } = this.limiter;
    const { at } = this.clock;
    const latency = this.delay + (this.insert && this.spec ? insertDelay(this.rate, this.spec) : 0);
    if (this.insert && frame + left.length <= at) return;
    const rawL = inputs[0]?.[0], rawR = inputs[0]?.[1] ?? rawL;
    for (let i = 0; i < left.length; i++) {
      original[0] = mix[0] = rawL?.[i] ?? 0;
      original[1] = mix[1] = rawR?.[i] ?? 0;
      this.bus.process(mix, inputs, i);
      this.past.process(original);
      if (this.insert) {
        const now = frame + i - this.bus.delay;
        if (now < at) {
          left[i] = right[i] = 0;
          continue;
        }
        this.insert.process(mix, original, this.position(now));
      }
      this.limiter.process();
      const wet = this.wet.next(this.fade), trim = this.trim.next(this.fade);
      mix[0] *= trim;
      mix[1] *= trim;
      this.match.process(original, mix);
      const ending = this.fadeEnding(frame + i - latency);
      mix[0] *= ending;
      mix[1] *= ending;
      left[i] = original[0] + (mix[0] - original[0]) * wet;
      right[i] = original[1] + (mix[1] - original[1]) * wet;
      this.meter.add(left[i], right[i]);
    }
    this.frames += left.length;
    if (this.frames < this.interval) return;
    this.frames %= this.interval;
    const peaks = this.tracks ? this.bus.peaks.slice() : [];
    this.bus.peaks.fill(0);
    return { level: this.meter.read(), peaks };
  }
}
