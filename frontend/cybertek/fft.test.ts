import { expect, it } from "vitest";
import { curvePoints, readCurve } from "./fft";

const sampleRate = 8000;

function tone(hz: number, volume = .5): AudioBuffer {
  const samples = Float32Array.from({ length: sampleRate }, (_, index) => volume * Math.sin(2 * Math.PI * hz * index / sampleRate));
  return { sampleRate, length: samples.length, getChannelData: () => samples } as unknown as AudioBuffer;
}

function curveOf(audio: AudioBuffer, seconds = .5): Float32Array {
  const curve = new Float32Array(curvePoints);
  readCurve(audio, seconds, curve);
  return curve;
}

it.each([110, 440, 1760])("draws one peak for a %i Hz tone at its place on the logarithmic axis", hz => {
  const curve = curveOf(tone(hz));
  const expected = curvePoints * Math.log(hz / 45) / Math.log(3800 / 45);
  expect(Math.abs(curve.indexOf(Math.max(...curve)) - expected)).toBeLessThan(2);
  expect(curve.filter(value => value > .5).length).toBeLessThan(curvePoints / 4);
});

it("rises with the volume and is silent outside of the recording", () => {
  expect(Math.max(...curveOf(tone(440, .5)))).toBeGreaterThan(Math.max(...curveOf(tone(440, .05))));
  expect(Math.max(...curveOf(tone(440), 1))).toBe(0);
});
