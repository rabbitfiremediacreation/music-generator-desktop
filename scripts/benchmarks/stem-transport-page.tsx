import { useEffect } from "react";
import { createRoot } from "react-dom/client";
import { defaultMix, stemApi, type StemMix } from "./stems";
import { useStemTransport, type MixerTransport } from "./react/stems/useStemTransport";

const project = { frames: 44100 * 300, rate: 44100, roles: ["vocals", "drums", "bass", "other", "guitar", "piano"] };
const original = defaultMix(project);
const replaced = { ...original, tracks: [{ ...original.tracks[0], replacement: "layer" }, ...original.tracks.slice(1)] };
const removed = { ...original, tracks: original.tracks.slice(1) };
const root = createRoot(document.getElementById("root")!);
let latestContext: AudioContext | undefined;
let contexts = 0;
let requests = 0;
let current: MixerTransport;
let resolveReady: () => void;
let rejectReady: (cause: unknown) => void;

const BrowserAudioContext = window.AudioContext;
window.AudioContext = class extends BrowserAudioContext {
  constructor(options?: AudioContextOptions) {
    super(options);
    latestContext = this;
    contexts++;
  }
};
stemApi.projectAudio = async (_id, asset) => {
  requests++;
  return "/fixture.wav?asset=" + encodeURIComponent(asset);
};

function Benchmark({ mix }: { mix: StemMix }) {
  const transport = useStemTransport("benchmark", project, mix);
  useEffect(() => {
    current = transport;
    if (transport.error) rejectReady(transport.error);
    else if (Object.keys(transport.missing).length) rejectReady(new Error("Fixture audio is missing"));
    else if (transport.ready) resolveReady();
  }, [transport]);
  return null;
}

async function measure(mix: StemMix) {
  const initialRequests = requests;
  const initialContexts = contexts;
  let previous = performance.now();
  const start = previous;
  let longestFrameMs = 0;
  let animation: number;
  function sample(now: number) {
    longestFrameMs = Math.max(longestFrameMs, now - previous);
    previous = now;
    animation = requestAnimationFrame(sample);
  }
  animation = requestAnimationFrame(sample);
  try {
    await new Promise<void>((resolve, reject) => {
      resolveReady = resolve;
      rejectReady = reject;
      root.render(<Benchmark mix={mix} />);
    });
    const readyMs = performance.now() - start;
    await new Promise(requestAnimationFrame);
    return { readyMs, longestFrameMs, requests: requests - initialRequests, contexts: contexts - initialContexts };
  } finally {
    cancelAnimationFrame(animation);
  }
}

Object.assign(window, {
  stemBenchmark: {
    open: () => measure(original),
    replace: () => measure(replaced),
    remove: () => measure(removed),
    lifecycle: async () => {
      const opened = latestContext?.state;
      current.play(true);
      const deadline = performance.now() + 2000;
      while (!current.getPosition().playing && performance.now() < deadline) {
        await new Promise(requestAnimationFrame);
      }
      const playing = current.getPosition().playing;
      current.play(false);
      await new Promise(resolve => setTimeout(resolve, 100));
      const paused = latestContext?.state;
      root.unmount();
      await new Promise(resolve => setTimeout(resolve, 100));
      return { opened, playing, paused, closed: latestContext?.state };
    },
  },
});
