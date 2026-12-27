import { MASTER_TRACKS } from "../types";
import { InsertBridge } from "./bridge";
import type { InsertMessage } from "./insert";
import { MasterProcessor } from "./processor";
import type { LiveMeters, LiveSettings } from "./types";
import processorUrl from "./worklet?worker&url";

export interface LiveGraph {
  inputs: GainNode[];
  output: AudioNode;
  configure: (settings: LiveSettings) => void;
  insert: InsertBridge["connect"];
  transport: InsertBridge["transport"];
  latency: InsertBridge["latency"];
  dispose: () => void;
}

/** Reuse the module when a second mastering dialog uses the same song deck. */
const modules = new WeakMap<AudioContext, Promise<void>>();

export async function createGraph(context: AudioContext, meters: (levels: LiveMeters) => void): Promise<LiveGraph> {
  const inputs = Array.from({ length: 1 + MASTER_TRACKS.length }, () => {
    const input = context.createGain();
    input.channelCount = 2;
    input.channelCountMode = "explicit";
    return input;
  });
  if (context.audioWorklet) {
    try {
      const loaded = modules.get(context) ?? context.audioWorklet.addModule(processorUrl);
      modules.set(context, loaded);
      await loaded;
      const output = new AudioWorkletNode(context, "live-master", {
        numberOfInputs: inputs.length, numberOfOutputs: 1, outputChannelCount: [2],
      });
      inputs.forEach((input, i) => input.connect(output, 0, i));
      const bridge = new InsertBridge(context.sampleRate, command =>
        output.port.postMessage(command, "audio" in command ? [command.audio] : []));
      output.port.onmessage = ({ data }: MessageEvent<LiveMeters | InsertMessage | { delay: number }>) => {
        if ("delay" in data) bridge.limiter = data.delay;
        else if ("level" in data) meters(data);
        else bridge.receive(data);
      };
      return {
        inputs, output, insert: bridge.connect, transport: bridge.transport, latency: bridge.latency,
        configure: settings => output.port.postMessage(settings),
        dispose() {
          bridge.connect();
          output.port.onmessage = null;
          output.port.postMessage(null);
          output.port.close();
          inputs.forEach(input => input.disconnect());
          output.disconnect();
        },
      };
    } catch (error) {
      modules.delete(context);
      if (context.state === "closed") throw error;
    }
  }
  return legacyGraph(context, inputs, meters);
}

/** Webviews without audio worklets use the same DSP on ten discrete input channels. */
function legacyGraph(context: AudioContext, inputs: GainNode[], meters: (levels: LiveMeters) => void): LiveGraph {
  const merger = context.createChannelMerger(inputs.length * 2);
  const splitters = inputs.map((input, i) => {
    const split = context.createChannelSplitter(2);
    input.connect(split);
    split.connect(merger, 0, 2 * i);
    split.connect(merger, 1, 2 * i + 1);
    return split;
  });
  const bridge = new InsertBridge(context.sampleRate, command => processor.command(command));
  const processor = new MasterProcessor(context.sampleRate, bridge.receive);
  bridge.limiter = processor.delay;
  const output = context.createScriptProcessor(1024, inputs.length * 2, 2);
  merger.connect(output);
  output.onaudioprocess = ({ inputBuffer: input, outputBuffer: result, playbackTime }) => {
    const channels = inputs.map((_, i) => [input.getChannelData(2 * i), input.getChannelData(2 * i + 1)]);
    const snapshot = processor.render(channels, result.getChannelData(0), result.getChannelData(1), Math.round(playbackTime * context.sampleRate));
    if (snapshot) meters(snapshot);
  };
  return {
    inputs, output, insert: bridge.connect, transport: bridge.transport, latency: bridge.latency,
    configure: settings => processor.configure(settings),
    dispose() {
      bridge.connect();
      output.onaudioprocess = null;
      [...inputs, ...splitters, merger, output].forEach(node => node.disconnect());
    },
  };
}
