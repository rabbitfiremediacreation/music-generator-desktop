import { afterEach, expect, it, vi } from "vitest";
import { defaultFxReturns, mapFxSlots } from "../../stem-returns";
import { defaultMix, defaultTrack } from "../../stems";
import type { Position, TransportMessage } from "./transport-core";

afterEach(() => vi.unstubAllGlobals());

async function createProcessor(frames: number, report: (status: Position) => void) {
  class AudioProcessor {
    port = { postMessage: report, onmessage: (_event: { data: TransportMessage }) => {} };
  }
  type Processor = new (options: { processorOptions: { rate: number; frames: number } }) => AudioProcessor & {
    process: (inputs: Float32Array[][], outputs: Float32Array[][]) => boolean;
  };
  let Processor!: Processor;
  vi.stubGlobal("sampleRate", 44100);
  vi.stubGlobal("AudioWorkletProcessor", AudioProcessor);
  vi.stubGlobal("registerProcessor", (_name: string, actual: Processor) => { Processor = actual; });
  vi.resetModules();
  await import("./transport-worklet");
  return new Processor({ processorOptions: { rate: 44100, frames } });
}

it("reports the natural end between meter updates", async () => {
  const report = vi.fn<(status: Position) => void>();
  const processor = await createProcessor(128, report);
  const samples = new Float32Array(128).fill(.25);
  processor.port.onmessage({ data: { type: "audio", asset: "vocals", pcm: { left: samples, right: samples } } });
  processor.port.onmessage({ data: { type: "mix", mix: defaultMix({ roles: ["vocals"], frames: 128 }) } });
  processor.port.onmessage({ data: { type: "play", playing: true, revision: 3 } });
  const left = new Float32Array(128), right = new Float32Array(128);
  processor.process([], [[left, right]]);
  expect(left).toEqual(samples);
  expect(report).toHaveBeenCalledTimes(1);

  processor.process([], [[left, right]]);
  expect(report).toHaveBeenLastCalledWith(expect.objectContaining({ frame: 128, playing: false, playRevision: 3 }));
  expect(left).toEqual(new Float32Array(128));
  expect(right).toEqual(left);
});

it("reports return peaks and compression even when they occur between meter updates", async () => {
  const frames = 2048;
  const reports: Position[] = [];
  const processor = await createProcessor(frames, report => reports.push(structuredClone(report)));
  const left = new Float32Array(frames);
  const right = new Float32Array(frames);
  left[0] = .5;
  right[0] = .125;
  processor.port.onmessage({ data: { type: "audio", asset: "vocals", pcm: { left, right } } });
  processor.port.onmessage({ data: { type: "mix", mix: {
    tracks: [{ ...defaultTrack("vocals"), sends: [0, 100, 0, 0] }], first: 0, end: frames, looping: false, master_db: 0,
    fx_returns: mapFxSlots(slot => slot === 1 ? {
      effect: { kind: "delay", time_ms: 10, feedback: 0, damping_hz: 8000 }, level: 100,
      fx: { dynamics: { mix: 100, attack_ms: .1, threshold_db: -36, ratio: 4 } },
    } : defaultFxReturns[slot]),
  } } });
  processor.port.onmessage({ data: { type: "play", playing: true } });
  const output = [new Float32Array(128), new Float32Array(128)];
  for (let block = 0; block < 11; block++) processor.process([], [output]);
  expect(reports).toHaveLength(2);
  expect(reports[0].returnStereo[1]).toEqual([0, 0]);
  expect(reports[1].returnStereo[1][0]).toBeGreaterThan(.1);
  expect(reports[1].returnStereo[1][1]).toBeCloseTo(reports[1].returnStereo[1][0] / 4, 6);
  expect(reports[1].returnReduction[1]).toBeGreaterThan(0);
});

it("publishes separate group levels and gain reduction between meter updates", async () => {
  const frames = 4096;
  const reports: Position[] = [];
  const processor = await createProcessor(frames, report => reports.push(structuredClone(report)));
  const left = new Float32Array(frames);
  const right = new Float32Array(frames);
  left.fill(.5, 128, 256);
  right.fill(.125, 128, 256);
  processor.port.onmessage({ data: { type: "audio", asset: "kick", pcm: { left, right } } });
  processor.port.onmessage({ data: { type: "audio", asset: "bass", pcm: { left: right, right: left } } });
  processor.port.onmessage({ data: { type: "mix", mix: {
    ...defaultMix({ roles: ["kick", "bass"], frames }),
    groups: { drums: { fx: { dynamics: { mix: 100, attack_ms: .1, threshold_db: -36, ratio: 4 } } } },
  } } });
  processor.port.onmessage({ data: { type: "play", playing: true } });
  const output = [new Float32Array(128), new Float32Array(128)];
  for (let block = 0; block < 21; block++) processor.process([], [output]);

  expect(reports).toHaveLength(3);
  expect(reports[1].groupStereo?.bass).toEqual([.125, .5]);
  const drums = reports[1].groupStereo?.drums;
  expect(drums?.[0]).toBeGreaterThan(0);
  expect(drums?.[1]).toBeCloseTo(drums![0] / 4, 6);
  expect(reports[1].groupReduction?.drums).toBeGreaterThan(0);
  expect(reports[1].groupReduction?.bass).toBe(0);
  expect(reports[2].groupStereo).toEqual({ bass: [0, 0], drums: [0, 0] });
});
