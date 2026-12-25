import { audibleTracks, defaultTrack, hasStemSolo, type StemMix } from "../../stems";
import { defaultFxReturns, fxSlots, mapFxSlots, returnSoloActive, type FxSlots } from "../../stem-returns";
import { trackGroup, type TrackGroup } from "../../stem-groups";
import { Detune } from "./dsp-detune";
import { EffectBus } from "./dsp-returns";
import { DspMaximizer } from "./dsp-maximizer";
import { Smoothed } from "./dsp-smoothed";
import { amplitude, DspMaster, DspStrip } from "./dsp-strip";

export interface Pcm { left: Float32Array; right: Float32Array }
export type StereoPeak = [number, number];
export interface Position {
  frame: number; playing: boolean; playRevision: number; peaks: number[]; master: number;
  stereo: StereoPeak[]; masterStereo: StereoPeak; reduction: number[]; masterReduction: number;
  returnStereo: FxSlots<StereoPeak>; returnReduction: FxSlots<number>;
  groupStereo?: Partial<Record<TrackGroup, StereoPeak>>; groupReduction?: Partial<Record<TrackGroup, number>>;
}
export type TransportMessage =
  | { type: "audio"; asset: string; pcm: Pcm }
  | { type: "mix"; mix: StemMix }
  | { type: "seek"; frame: number }
  | { type: "compare"; original: boolean }
  | { type: "mono"; mono: boolean }
  | { type: "play"; playing: boolean; revision?: number };

interface GroupBus { group: TrackGroup; dsp: DspStrip; left: number; right: number; peak: StereoPeak; reduction: number }
interface Channel { role: string; asset: string; pcm?: Pcm; detune: Detune; dsp: DspStrip; fadeIn: number; fadeOut: number; sends: FxSlots<Smoothed>; group?: GroupBus }

/** Both monitor paths share the same sample clock, even at a different device rate. */
export class StemTransport {
  private frame = 0;
  private playing = false;
  private first = 0;
  private end: number;
  private loop = false;
  private readonly assets = new Map<string, Pcm>();
  private channels: Channel[] = [];
  private master: DspMaster;
  private readonly maximizer: DspMaximizer;
  private readonly buses: FxSlots<EffectBus>;
  private activeBuses: EffectBus[] = [];
  private groupBuses: GroupBus[] = [];
  private readonly dry = new Smoothed(1);
  private readonly sendSlew: number;
  private comparison = 0;
  private compareTarget = 0;
  private mono = 0;
  private monoTarget = 0;
  private increment: number;
  private transition: number;
  private status: Position;

  constructor(private rate: number, private frames: number, private outputRate = rate) {
    this.end = frames;
    this.increment = rate / outputRate;
    this.transition = 1 / (outputRate * .008);
    this.sendSlew = 1 - Math.exp(-1 / (outputRate * .008));
    this.master = new DspMaster(outputRate);
    this.maximizer = new DspMaximizer(outputRate);
    this.buses = mapFxSlots(slot => new EffectBus(slot, outputRate));
    this.status = { frame: 0, playing: false, playRevision: 0, peaks: [], master: 0,
      stereo: [], masterStereo: [0, 0], reduction: [], masterReduction: 0,
      returnStereo: mapFxSlots(() => [0, 0]), returnReduction: mapFxSlots(() => 0) };
  }

  receive(message: TransportMessage) {
    switch (message.type) {
      case "audio":
        this.assets.set(message.asset, message.pcm);
        for (const channel of this.channels) {
          if (channel.asset === message.asset) channel.pcm = message.pcm;
        }
        break;
      case "mix": this.configure(message.mix); break;
      case "seek":
        this.frame = Math.max(this.first, Math.min(this.end, Math.round(message.frame)));
        this.reset();
        break;
      case "compare":
        this.compareTarget = Number(message.original);
        if (!this.playing) this.comparison = this.compareTarget;
        break;
      case "mono":
        this.monoTarget = Number(message.mono);
        if (!this.playing) this.mono = this.monoTarget;
        break;
      case "play":
        if (message.playing && this.frame >= this.end) { this.frame = this.first; this.reset(); }
        this.playing = message.playing;
        this.status.playRevision = message.revision ?? 0;
        break;
    }
  }

  /** Without a loop the maximizer still gives back what it holds after the last frame. */
  private get stop() { return this.end + (this.loop ? 0 : this.maximizer.delay * this.increment); }

  private reset() {
    this.restart();
    this.maximizer.reset();
  }

  /** Forget what came before. The maximizer still holds the end of a loop that has to be heard. */
  private restart() {
    for (const channel of this.channels) { channel.detune.reset(); channel.dsp.reset(); }
    for (const bus of this.activeBuses) bus.reset();
    for (const group of this.groupBuses) group.dsp.reset();
    this.master.reset();
  }

  private configure(mix: StemMix) {
    const previous = new Map(this.channels.map(channel => [channel.role, channel]));
    this.channels = mix.tracks.map(track => {
      const asset = track.replacement ?? track.role;
      const channel = previous.get(track.role);
      return channel?.asset === asset ? channel : {
        role: track.role, asset, pcm: this.assets.get(asset), detune: new Detune(this.rate), dsp: new DspStrip(this.outputRate), fadeIn: 0, fadeOut: 0,
        sends: mapFxSlots(() => new Smoothed(0)),
      };
    });
    const retained = new Set(["original", ...this.channels.map(channel => channel.asset)]);
    for (const asset of this.assets.keys()) {
      if (!retained.has(asset)) this.assets.delete(asset);
    }
    if (this.status.peaks.length !== this.channels.length) {
      this.status.peaks = this.channels.map(() => 0);
      this.status.stereo = this.channels.map(() => [0, 0]);
      this.status.reduction = this.channels.map(() => 0);
    }
    const changed = mix.first !== this.first || mix.end !== this.end;
    this.first = mix.first;
    this.end = Math.min(this.frames, mix.end);
    this.loop = mix.looping;
    if (this.frame < this.first || this.frame > this.stop || (changed && this.frame === this.end)) {
      this.frame = this.first;
      this.reset();
    }
    const audible = new Set(audibleTracks(mix).map(track => track.role));
    const returns = mix.fx_returns ?? defaultFxReturns;
    const soloReturns = returnSoloActive(returns);
    // An isolated return still needs the source channels to feed its sends.
    this.dry.set(!soloReturns || hasStemSolo(mix) ? 1 : 0, !this.playing);
    for (const bus of this.buses) {
      const settings = returns[bus.slot];
      const routed = mix.tracks.some(track => (track.sends?.[bus.slot] ?? 0) > 0);
      bus.configure(settings, routed, !settings.mute && (!soloReturns || !!settings.solo), !this.playing);
    }
    this.activeBuses = this.buses.filter(bus => bus.active);
    this.master.configure(mix.master_off ? 0 : amplitude(mix.master_db), mix.master_comp ?? 0, mix.master_limit ?? 0,
      mix.master_dynamics, !this.playing);
    this.maximizer.configure(mix.master_maximizer, !this.playing);
    const groups = new Map<TrackGroup, GroupBus>();
    if (mix.groups) for (const name of new Set(mix.tracks.map(track => trackGroup(track.role)))) {
      const bus = this.groupBuses.find(group => group.group === name) ?? {
        group: name, dsp: new DspStrip(this.outputRate), left: 0, right: 0, peak: [0, 0], reduction: 1,
      };
      bus.dsp.configure({ ...defaultTrack(name), ...mix.groups[name] }, true, !this.playing);
      groups.set(name, bus);
    }
    this.groupBuses = [...groups.values()];
    this.status.groupStereo = Object.fromEntries(this.groupBuses.map(bus => [bus.group, bus.peak]));
    this.status.groupReduction = {};
    for (const [index, track] of mix.tracks.entries()) {
      const channel = this.channels[index];
      channel.group = groups.get(trackGroup(track.role));
      channel.detune.configure(track.detune_cents ?? 0, !this.playing);
      channel.dsp.configure(track, audible.has(track.role), !this.playing);
      channel.fadeIn = track.fade_in * this.rate;
      channel.fadeOut = track.fade_out * this.rate;
      for (const slot of fxSlots) channel.sends[slot].set((track.sends?.[slot] ?? 0) / 100, !this.playing);
    }
  }

  render(left: Float32Array, right: Float32Array): Position {
    const { stereo, masterStereo, peaks, reduction, returnStereo, returnReduction } = this.status;
    const original = this.assets.get("original");
    reduction.fill(1);
    returnReduction.fill(1);
    let masterReduction = 1;
    masterStereo[0] = masterStereo[1] = 0;
    for (const peak of stereo) peak[0] = peak[1] = 0;
    for (const peak of returnStereo) peak[0] = peak[1] = 0;
    for (const bus of this.groupBuses) {
      bus.peak[0] = bus.peak[1] = 0;
      bus.reduction = 1;
    }
    for (let sample = 0; sample < left.length;) {
      if (this.frame >= this.stop) {
        if (this.playing && this.loop) { this.frame = this.first + (this.frame - this.end) % (this.end - this.first); this.restart(); }
        else { this.frame = this.end; this.playing = false; }
      }
      if (!this.playing) {
        left.fill(0, sample);
        right.fill(0, sample);
        break;
      }
      const index = this.frame < this.end ? Math.floor(this.frame) : this.frames;
      const fraction = this.frame - index;
      const next = index + 1 < this.end ? index + 1 : this.loop ? this.first : index;
      let l = 0, r = 0;
      for (const bus of this.activeBuses) { bus.left = 0; bus.right = 0; }
      for (const bus of this.groupBuses) { bus.left = 0; bus.right = 0; }
      for (let ch = 0; ch < this.channels.length; ch++) {
        const channel = this.channels[ch];
        if (!channel.pcm) continue;
        const rising = channel.fadeIn > 0 ? Math.min(1, (this.frame - this.first) / channel.fadeIn) : 1;
        const falling = channel.fadeOut > 0 ? Math.max(0, Math.min(1, (this.end - this.frame - 1) / channel.fadeOut)) : 1;
        if (channel.detune.active && this.frame < this.end) {
          channel.detune.process(channel.pcm, this.frame, this.increment);
          channel.dsp.process(channel.detune.output[0], channel.detune.output[1], rising * falling);
        } else channel.dsp.process(at(channel.pcm.left, index, next, fraction), at(channel.pcm.right, index, next, fraction), rising * falling);
        const pair = channel.dsp.output;
        stereo[ch][0] = Math.max(stereo[ch][0], Math.abs(pair[0]));
        stereo[ch][1] = Math.max(stereo[ch][1], Math.abs(pair[1]));
        reduction[ch] = Math.min(reduction[ch], channel.dsp.reductionGain);
        if (channel.group) {
          channel.group.left += pair[0]; channel.group.right += pair[1];
        } else {
          l += pair[0]; r += pair[1];
        }
        for (const bus of this.activeBuses) {
          const send = channel.sends[bus.slot].next(this.sendSlew);
          bus.left += pair[0] * send;
          bus.right += pair[1] * send;
        }
      }
      for (const bus of this.groupBuses) {
        bus.dsp.process(bus.left, bus.right, 1);
        const pair = bus.dsp.output;
        bus.peak[0] = Math.max(bus.peak[0], Math.abs(pair[0]));
        bus.peak[1] = Math.max(bus.peak[1], Math.abs(pair[1]));
        bus.reduction = Math.min(bus.reduction, bus.dsp.reductionGain);
        l += pair[0]; r += pair[1];
      }
      const dry = this.dry.next(this.sendSlew);
      l *= dry;
      r *= dry;
      for (const bus of this.activeBuses) {
        bus.process();
        const meter = returnStereo[bus.slot];
        meter[0] = Math.max(meter[0], Math.abs(bus.left));
        meter[1] = Math.max(meter[1], Math.abs(bus.right));
        returnReduction[bus.slot] = Math.min(returnReduction[bus.slot], bus.reductionGain);
        l += bus.left;
        r += bus.right;
      }
      this.master.process(l, r);
      const { mix, original: reference } = this.maximizer;
      mix.set(this.master.output);
      reference[0] = original ? at(original.left, index, next, fraction) : 0;
      reference[1] = original ? at(original.right, index, next, fraction) : 0;
      const ready = this.maximizer.process();
      this.frame += this.increment;
      if (!ready) continue;
      l = mix[0];
      r = mix[1];
      masterStereo[0] = Math.max(masterStereo[0], Math.abs(l));
      masterStereo[1] = Math.max(masterStereo[1], Math.abs(r));
      masterReduction = Math.min(masterReduction, this.master.reductionGain * this.maximizer.gain);
      this.comparison = approach(this.comparison, this.compareTarget, this.transition);
      if (original && this.comparison) {
        l += (reference[0] - l) * this.comparison;
        r += (reference[1] - r) * this.comparison;
      }
      this.mono = approach(this.mono, this.monoTarget, this.transition);
      const mid = (l + r) / 2;
      left[sample] = l + (mid - l) * this.mono;
      right[sample] = r + (mid - r) * this.mono;
      sample++;
    }
    for (let index = 0; index < peaks.length; index++) {
      peaks[index] = Math.max(stereo[index][0], stereo[index][1]);
      reduction[index] = reductionDb(reduction[index]);
    }
    for (const slot of fxSlots) returnReduction[slot] = reductionDb(returnReduction[slot]);
    for (const bus of this.groupBuses) this.status.groupReduction![bus.group] = reductionDb(bus.reduction);
    this.status.master = Math.max(...masterStereo);
    this.status.masterReduction = reductionDb(masterReduction);
    this.status.frame = Math.floor(Math.min(this.frame, this.end));
    this.status.playing = this.playing;
    return this.status;
  }
}

function reductionDb(gain: number) {
  return gain < 1 ? -20 * Math.log10(Math.max(1e-12, gain)) : 0;
}

function at(channel: Float32Array, index: number, next: number, fraction: number) {
  const a = channel[index] ?? 0;
  return fraction ? a + ((channel[next] ?? 0) - a) * fraction : a;
}

function approach(value: number, target: number, step: number) {
  return value < target ? Math.min(target, value + step) : Math.max(target, value - step);
}

export function readStereoWave(bytes: ArrayBuffer, frames: number, rate: number): Pcm {
  const data = new DataView(bytes);
  if (bytes.byteLength < 44 || data.getUint32(0) !== 0x52494646 || data.getUint32(8) !== 0x57415645) throw new Error("stem_output_invalid");
  const end = data.getUint32(4, true) + 8;
  if (end > bytes.byteLength) throw new Error("stem_output_invalid");
  let channels = 0;
  let sampleRate = 0;
  let audio: { body: number; size: number } | undefined;
  for (let start = 12; start < end;) {
    if (start + 8 > end) throw new Error("stem_output_invalid");
    const kind = data.getUint32(start);
    const size = data.getUint32(start + 4, true);
    const body = start + 8;
    start = body + size + (size % 2);
    if (start > end) throw new Error("stem_output_invalid");
    if (kind === 0x666d7420) {
      if (size < 16 || channels) throw new Error("stem_output_invalid");
      channels = data.getUint16(body + 2, true);
      sampleRate = data.getUint32(body + 4, true);
      if (!channels || !sampleRate || data.getUint16(body, true) !== 3 || data.getUint16(body + 14, true) !== 32
        || data.getUint16(body + 12, true) !== channels * 4 || data.getUint32(body + 8, true) !== sampleRate * channels * 4) {
        throw new Error("stem_output_invalid");
      }
    } else if (kind === 0x64617461) {
      if (audio) throw new Error("stem_output_invalid");
      audio = { body, size };
    }
  }
  const stride = channels * 4;
  if (!audio || !channels || !audio.size || audio.size % stride) throw new Error("stem_output_invalid");
  const count = audio.size / stride;
  if (sampleRate !== rate || (channels !== 1 && channels !== 2) || count > frames) throw new Error("stem_output_alignment");
  const left = new Float32Array(count);
  const right = new Float32Array(count);
  for (let index = 0; index < count; index++) {
    const offset = audio.body + index * stride;
    left[index] = data.getFloat32(offset, true);
    right[index] = channels === 2 ? data.getFloat32(offset + 4, true) : left[index];
    if (!(Number.isFinite(left[index]) && Number.isFinite(right[index]))) throw new Error("stem_output_invalid");
  }
  return { left, right };
}
