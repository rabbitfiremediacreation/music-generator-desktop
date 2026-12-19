import { expect, it } from "vitest";
import { bandCount, readSpectrum } from "./spectrum";

const sampleRate = 8000;

function tone(hz: number): AudioBuffer {
  const samples = Float32Array.from({ length: sampleRate }, (_, index) => .5 * Math.sin(2 * Math.PI * hz * index / sampleRate));
  return { sampleRate, length: samples.length, getChannelData: () => samples } as unknown as AudioBuffer;
}

it.each([[55, 0], [3200, bandCount - 1]])("hears a %i Hz tone in band %i", (hz, expected) => {
  const bands = new Float32Array(bandCount);
  readSpectrum(tone(hz), .5, bands);
  expect(bands.indexOf(Math.max(...bands))).toBe(expected);
  expect(Math.max(...bands)).toBeGreaterThan(.5);
});

it("is silent outside of the recording", () => {
  const bands = new Float32Array(bandCount).fill(1);
  readSpectrum(tone(440), 1, bands);
  expect([...bands]).toEqual(Array(bandCount).fill(0));
});
