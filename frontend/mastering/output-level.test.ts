import { expect, it } from "vitest";
import { measureOutput } from "./output-level";

it("reads separate peaks and applies the playback gain to momentary loudness", () => {
  const sampleRate = 48_000;
  const left = Float32Array.from({ length: sampleRate }, (_, frame) => 0.1 * Math.sin(2 * Math.PI * 1000 * frame / sampleRate));
  const right = left.map(value => value / 2);
  const buffer = {
    sampleRate, length: left.length, numberOfChannels: 2,
    getChannelData: (channel: number) => channel ? right : left,
  } as AudioBuffer;
  const sample = { buffer, time: 0.8, gain: 1 };
  const full = measureOutput(sample)!;
  expect(full.left).toBeCloseTo(0.1);
  expect(full.right).toBeCloseTo(0.05);
  expect(full.loudness).toBeCloseTo(-22, 0);
  expect(measureOutput({ ...sample, gain: 0.5 })!.loudness - full.loudness).toBeCloseTo(-6.02, 2);
  expect(measureOutput({ ...sample, time: 1.05, loop: true })!.loudness).toBeCloseTo(full.loudness, 2);
});
