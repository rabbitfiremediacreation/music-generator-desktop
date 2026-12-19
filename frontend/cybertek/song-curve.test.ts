import { expect, it } from "vitest";
import { curvePoints, readCurve } from "./song-curve";

function tone(hz: number, sampleRate: number): AudioBuffer {
  const samples = Float32Array.from({ length: sampleRate }, (_, index) => .5 * Math.sin(2 * Math.PI * hz * index / sampleRate));
  return { sampleRate, getChannelData: () => samples } as unknown as AudioBuffer;
}

it.each([8000, 44100])("draws a tone at its place on the logarithmic axis at %i samples per second", sampleRate => {
  const curve = readCurve(tone(1760, sampleRate), .5);
  expect(curve).toHaveLength(curvePoints);
  const expected = curvePoints * Math.log(1760 / 45) / Math.log(3800 / 45);
  expect(Math.abs(curve.indexOf(Math.max(...curve)) - expected)).toBeLessThan(4);
});
