// @vitest-environment happy-dom
import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { defaultMix, defaultTrack, type StemProject } from "../../stems";
import { readStereoWave, StemTransport, type Position, type TransportMessage } from "./transport-core";
import type { DecodeRequest, DecodeResult } from "./stem-decode-worker";
import { stereoEnvelope } from "./stereo-envelope";
import { useStemTransport } from "./useStemTransport";

vi.mock("@tauri-apps/api/core", () => ({ invoke: async (_operation: string, args: { role: string }) => args.role, convertFileSrc: (path: string) => path }));
beforeEach(() => {
  vi.stubGlobal("Worker", class {
    onmessage: ((event: { data: DecodeResult }) => void) | null = null;
    postMessage(input: DecodeRequest) {
      const pcm = "bytes" in input ? readStereoWave(input.bytes, input.frames, input.rate) : input.pcm;
      this.onmessage?.({ data: { pcm, waveform: stereoEnvelope(pcm, input.frames) } });
    }
    terminate() {}
  });
});
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

const project: StemProject = {
  rate: 44100, channels: 2, frames: 4, source_start_frame: 0, source_frames: 4, roles: ["vocals"],
  engine: "Demucs", engine_version: "4.0.1", backend: "cpu", original_peak: 0, track_peaks: [],
};

function wav(left = .5, right = -.25) {
  const bytes = new ArrayBuffer(52);
  const wave = new DataView(bytes);
  wave.setUint32(0, 0x52494646); wave.setUint32(4, 44, true); wave.setUint32(8, 0x57415645);
  wave.setUint32(12, 0x666d7420); wave.setUint32(16, 16, true); wave.setUint16(20, 3, true); wave.setUint16(22, 2, true);
  wave.setUint32(24, 44100, true); wave.setUint32(28, 352800, true); wave.setUint16(32, 8, true); wave.setUint16(34, 32, true);
  wave.setUint32(36, 0x64617461); wave.setUint32(40, 8, true);
  wave.setFloat32(44, left, true); wave.setFloat32(48, right, true);
  return new Response(bytes);
}

it("fetches only changed assets and retries only missing tracks", async () => {
  class Worklet {
    port = { postMessage: vi.fn(), close: vi.fn() };
    connect() {}
    disconnect() {}
  }
  const createContext = vi.fn();
  class Context {
    constructor() { createContext(); }
    audioWorklet = { addModule: async () => {} };
    suspend = async () => {};
    close = async () => {};
  }
  let replacementAvailable = false;
  const fetchAudio = vi.fn(async (path: string) => path === "replacement" && !replacementAvailable
    ? new Response(null, { status: 404 }) : wav());
  vi.stubGlobal("fetch", fetchAudio);
  vi.stubGlobal("AudioContext", Context);
  vi.stubGlobal("AudioWorkletNode", Worklet);

  const mix = defaultMix(project);
  const transport = renderHook(value => useStemTransport("project", project, value), { initialProps: mix });
  const ready = () => waitFor(() => expect(transport.result.current.ready).toBe(true));
  await ready();
  const waveform = transport.result.current.waveforms.vocals;

  const added = { ...mix, tracks: [defaultTrack("layer"), ...mix.tracks] };
  transport.rerender(added);
  await ready();
  const replaced = { ...added, tracks: [{ ...added.tracks[0], replacement: "replacement" }, ...mix.tracks] };
  transport.rerender(replaced);
  await ready();
  expect(transport.result.current.missing.replacement).toBeTruthy();
  replacementAvailable = true;
  act(() => transport.result.current.retry());
  await ready();
  expect(transport.result.current.missing.replacement).toBeUndefined();
  transport.rerender(mix);
  await ready();

  expect(fetchAudio.mock.calls.map(([path]) => path)).toEqual(["original", "vocals", "layer", "replacement", "replacement"]);
  expect(createContext).toHaveBeenCalledOnce();
  expect(transport.result.current.waveforms.vocals).toBe(waveform);
  expect(Object.keys(transport.result.current.waveforms)).toEqual(["original", "vocals"]);
  transport.rerender(replaced);
  await ready();
  expect(fetchAudio.mock.lastCall).toEqual(["replacement", expect.anything()]);
  expect(fetchAudio).toHaveBeenCalledTimes(6);
});

it.each([false, true])("keeps an empty mix silent after deleting its last track (single song: %s)", async singleSong => {
  const commands: TransportMessage[] = [];
  class Worklet {
    port = { postMessage: (message: TransportMessage) => commands.push(message), close: vi.fn() };
    connect() {}
    disconnect() {}
  }
  class Context {
    audioWorklet = { addModule: async () => {} };
    close = async () => {};
    suspend = async () => {};
  }
  vi.stubGlobal("fetch", async () => wav());
  vi.stubGlobal("AudioContext", Context);
  vi.stubGlobal("AudioWorkletNode", Worklet);
  const song = singleSong ? { left: new Float32Array(4), right: new Float32Array(4) } : undefined;
  const mix = defaultMix(project);
  const transport = renderHook(value => useStemTransport("project", project, value, song), { initialProps: mix });
  await waitFor(() => expect(transport.result.current.ready).toBe(true));
  commands.length = 0;
  transport.rerender({ ...mix, tracks: [] });
  await waitFor(() => expect(transport.result.current.ready).toBe(true));
  expect(commands).toContainEqual({ type: "compare", original: false });
  expect(commands.filter(message => message.type === "audio")).toEqual([]);
});

it.each(["playing", "paused", "finished"] as const)("keeps the playback clock during a replacement while %s", async phase => {
  const dsp = new StemTransport(project.rate, project.frames);
  let onPosition: (value: Position) => void = () => {};
  class Worklet {
    port = {
      postMessage: (message: TransportMessage) => dsp.receive(message),
      set onmessage(listener: ((event: { data: Position }) => void) | null) {
        onPosition = value => listener?.({ data: value });
      },
      close: vi.fn(),
    };
    connect() {}
    disconnect() {}
  }
  class Context {
    audioWorklet = { addModule: async () => {} };
    suspend = vi.fn().mockResolvedValue(undefined);
    resume = vi.fn().mockResolvedValue(undefined);
    close = vi.fn().mockResolvedValue(undefined);
  }
  let finishFetch!: (response: Response) => void;
  vi.stubGlobal("fetch", (path: string) => path === "layer"
    ? new Promise<Response>(resolve => { finishFetch = resolve; })
    : Promise.resolve(wav()));
  vi.stubGlobal("AudioContext", Context);
  vi.stubGlobal("AudioWorkletNode", Worklet);

  const mix = defaultMix(project);
  const transport = renderHook(value => useStemTransport("project", project, value), { initialProps: mix });
  const tick = (samples: number) => {
    const left = new Float32Array(samples);
    const right = new Float32Array(samples);
    act(() => onPosition(dsp.render(left, right)));
    return { left, right };
  };
  await waitFor(() => expect(transport.result.current.ready).toBe(true));
  expect(transport.result.current.waveforms.vocals.left.slice(0, 2)).toEqual(new Float32Array([.5, .5]));
  await act(async () => transport.result.current.play(true));
  tick(1);

  transport.rerender({ ...mix, tracks: [{ ...mix.tracks[0], replacement: "layer" }] });
  await waitFor(() => expect(finishFetch).toBeTypeOf("function"));
  if (phase === "paused") act(() => transport.result.current.play(false));
  if (phase === "finished") tick(project.frames);
  await act(async () => finishFetch(wav(-.125, .75)));
  await waitFor(() => expect(transport.result.current.ready).toBe(true));

  expect(transport.result.current.waveforms.vocals).toBeUndefined();
  expect(transport.result.current.waveforms.layer.right.slice(0, 2)).toEqual(new Float32Array([.75, .75]));
  expect(transport.result.current.getPosition()).toMatchObject({
    frame: phase === "finished" ? project.frames : 1, playing: phase === "playing",
  });
  expect(tick(1).right).toEqual(new Float32Array([0]));
});

it("suspends on pause and hide, ignores stale resume, and closes on unmount", async () => {
  const commands: TransportMessage[] = [];
  class Worklet {
    port = { postMessage: (message: TransportMessage) => commands.push(message), close: vi.fn() };
    connect() {}
    disconnect() {}
  }
  let state: AudioContextState = "running";
  let finishResume!: () => void;
  const suspend = vi.fn(async () => { state = "suspended"; });
  const resume = vi.fn(async () => {
    state = "running";
    await new Promise<void>(resolve => { finishResume = resolve; });
  });
  const close = vi.fn(async () => { state = "closed"; });
  class Context {
    audioWorklet = { addModule: async () => {} };
    suspend = suspend;
    resume = resume;
    close = close;
  }
  vi.stubGlobal("fetch", async () => wav());
  vi.stubGlobal("AudioContext", Context);
  vi.stubGlobal("AudioWorkletNode", Worklet);
  const mix = defaultMix(project);
  const transport = renderHook(visible => useStemTransport("project", project, mix, undefined, visible), { initialProps: true });
  await waitFor(() => expect(transport.result.current.ready).toBe(true));
  expect(state).toBe("suspended");

  act(() => transport.result.current.play(true));
  expect(state).toBe("running");
  act(() => transport.result.current.play(false));
  await act(async () => finishResume());
  expect(state).toBe("suspended");
  expect(commands.filter(command => command.type === "play" && command.playing)).toHaveLength(0);

  act(() => transport.result.current.play(true));
  await act(async () => finishResume());
  expect(state).toBe("running");
  transport.rerender(false);
  expect(state).toBe("suspended");
  transport.rerender(true);
  expect(state).toBe("suspended");
  transport.unmount();
  expect(state).toBe("closed");
  expect(close).toHaveBeenCalledOnce();
});
