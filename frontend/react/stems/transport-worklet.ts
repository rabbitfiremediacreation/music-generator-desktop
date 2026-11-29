import { StemTransport, type Position, type StereoPeak, type TransportMessage } from "./transport-core";
import { fxSlots, mapFxSlots } from "../../stem-returns";
import { trackGroups } from "../../stem-groups";

declare abstract class AudioWorkletProcessor {
  readonly port: MessagePort;
}
declare const sampleRate: number;
type Options = { processorOptions: { rate: number; frames: number } };
declare function registerProcessor(name: string, processor: new (options: Options) => AudioWorkletProcessor): void;

class StemProcessor extends AudioWorkletProcessor {
  private transport: StemTransport;
  private playing = false;
  private counter = 0;
  private stereo: StereoPeak[] = [];
  private master: StereoPeak = [0, 0];
  private returnStereo = mapFxSlots<StereoPeak>(() => [0, 0]);
  private reduction: number[] = [];
  private masterReduction = 0;
  private returnReduction = mapFxSlots(() => 0);
  private groupStereo: NonNullable<Position["groupStereo"]> = {};
  private groupReduction: NonNullable<Position["groupReduction"]> = {};

  constructor(options: Options) {
    super();
    const { rate, frames } = options.processorOptions;
    this.transport = new StemTransport(rate, frames, sampleRate);
    this.port.onmessage = ({ data }: MessageEvent<TransportMessage>) => {
      this.transport.receive(data);
      if (data.type === "mix") {
        this.stereo = data.mix.tracks.map(() => [0, 0]);
        this.reduction = data.mix.tracks.map(() => 0);
      }
      if (data.type === "seek" || data.type === "play") {
        this.counter = 10;
        this.reduction.fill(0);
        this.masterReduction = 0;
        this.returnReduction.fill(0);
      }
      if (data.type === "mix" || data.type === "seek" || data.type === "play") this.clearGroupMeters();
    };
  }

  private clearGroupMeters() {
    this.groupStereo = {};
    this.groupReduction = {};
  }

  process(_inputs: Float32Array[][], outputs: Float32Array[][]) {
    const [left, right] = outputs[0];
    const status = this.transport.render(left, right);
    const stopped = this.playing && !status.playing;
    this.playing = status.playing;
    for (let i = 0; i < this.stereo.length; i++) {
      this.stereo[i][0] = Math.max(this.stereo[i][0], status.stereo[i][0]);
      this.stereo[i][1] = Math.max(this.stereo[i][1], status.stereo[i][1]);
      this.reduction[i] = Math.max(this.reduction[i], status.reduction[i]);
    }
    this.master[0] = Math.max(this.master[0], status.masterStereo[0]);
    this.master[1] = Math.max(this.master[1], status.masterStereo[1]);
    this.masterReduction = Math.max(this.masterReduction, status.masterReduction);
    for (const slot of fxSlots) {
      const peak = this.returnStereo[slot];
      const current = status.returnStereo[slot];
      peak[0] = Math.max(peak[0], current[0]);
      peak[1] = Math.max(peak[1], current[1]);
      this.returnReduction[slot] = Math.max(this.returnReduction[slot], status.returnReduction[slot]);
    }
    for (const group of trackGroups) {
      const current = status.groupStereo?.[group];
      if (!current) continue;
      const peak = this.groupStereo[group] ??= [0, 0];
      peak[0] = Math.max(peak[0], current[0]);
      peak[1] = Math.max(peak[1], current[1]);
      this.groupReduction[group] = Math.max(this.groupReduction[group] ?? 0, status.groupReduction?.[group] ?? 0);
    }
    if (++this.counter >= 10 || stopped) {
      this.port.postMessage({ frame: status.frame, playing: status.playing, playRevision: status.playRevision, stereo: this.stereo, masterStereo: this.master,
        peaks: this.stereo.map(([l, r]) => Math.max(l, r)), master: Math.max(this.master[0], this.master[1]),
        reduction: this.reduction, masterReduction: this.masterReduction,
        returnStereo: this.returnStereo, returnReduction: this.returnReduction,
        groupStereo: this.groupStereo, groupReduction: this.groupReduction } satisfies Position);
      this.counter = 0;
      for (const pair of this.stereo) pair[0] = pair[1] = 0;
      for (const pair of this.returnStereo) pair[0] = pair[1] = 0;
      this.master[0] = this.master[1] = 0;
      this.reduction.fill(0);
      this.masterReduction = 0;
      this.returnReduction.fill(0);
      this.clearGroupMeters();
    }
    return true;
  }
}

registerProcessor("stem-transport", StemProcessor);
