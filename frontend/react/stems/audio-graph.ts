import type { StemProject } from "../../stems";
import { mapFxSlots } from "../../stem-returns";
import { StemTransport, type Position, type TransportMessage } from "./transport-core";
import processor from "./transport-worklet?worker&url";

export interface AudioGraph {
  send: (message: TransportMessage) => void;
  dispose: () => void;
}

function workletGraph(node: AudioWorkletNode, onPosition: (position: Position) => void): AudioGraph {
  node.port.onmessage = ({ data }: MessageEvent<Position>) => onPosition(data);

  return {
    send: message => node.port.postMessage(message, message.type === "audio"
      ? [...new Set([message.pcm.left.buffer, message.pcm.right.buffer])] : []),
    dispose: () => {
      node.port.onmessage = null;
      node.port.close();
      node.disconnect();
    },
  };
}

export async function createTransport(
  context: AudioContext, project: Pick<StemProject, "frames" | "rate">, onPosition: (value: Position) => void,
): Promise<AudioGraph> {
  if (context.audioWorklet) {
    try {
      await context.audioWorklet.addModule(processor);
      const node = new AudioWorkletNode(context, "stem-transport", {
        numberOfInputs: 0, numberOfOutputs: 1, outputChannelCount: [2],
        processorOptions: { rate: project.rate, frames: project.frames },
      });
      node.connect(context.destination);
      return workletGraph(node, onPosition);
    } catch {
      if (context.state === "closed") throw new Error("stem_audio_unavailable");
    }
  }

  const transport = new StemTransport(project.rate, project.frames, context.sampleRate);
  const node = context.createScriptProcessor(1024, 0, 2);
  node.onaudioprocess = event => {
    const output = event.outputBuffer;
    const position = transport.render(output.getChannelData(0), output.getChannelData(1));
    onPosition({ ...position, stereo: position.stereo.map(pair => [...pair]), masterStereo: [...position.masterStereo],
      reduction: [...position.reduction], returnStereo: mapFxSlots(slot => [...position.returnStereo[slot]]),
      returnReduction: mapFxSlots(slot => position.returnReduction[slot]),
      groupStereo: Object.fromEntries(Object.entries(position.groupStereo ?? {}).map(([group, pair]) => [group, [...pair]])),
      groupReduction: { ...position.groupReduction } });
  };
  node.connect(context.destination);
  return {
    send: message => transport.receive(message),
    dispose: () => { node.onaudioprocess = null; node.disconnect(); },
  };
}
