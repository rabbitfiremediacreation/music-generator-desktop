import { MasterProcessor } from "./processor";
import type { InsertCommand } from "./insert";
import type { LiveSettings } from "./types";

declare abstract class AudioWorkletProcessor { readonly port: MessagePort }
declare const sampleRate: number;
declare const currentFrame: number;
declare function registerProcessor(name: string, processor: new () => AudioWorkletProcessor): void;

class MasterWorklet extends AudioWorkletProcessor {
  private readonly processor = new MasterProcessor(sampleRate, block =>
    this.port.postMessage(block, "audio" in block ? [block.audio] : []));
  private active = true;

  constructor() {
    super();
    this.port.postMessage({ delay: this.processor.delay });
    this.port.onmessage = ({ data }: MessageEvent<LiveSettings | InsertCommand | null>) => {
      if (!data) this.active = false;
      else if ("options" in data) this.processor.configure(data);
      else this.processor.command(data);
    };
  }

  process(inputs: Float32Array[][], outputs: Float32Array[][]) {
    if (!this.active) return false;
    const snapshot = this.processor.render(inputs, outputs[0][0], outputs[0][1], currentFrame);
    if (snapshot) this.port.postMessage(snapshot);
    return true;
  }
}

registerProcessor("live-master", MasterWorklet);
