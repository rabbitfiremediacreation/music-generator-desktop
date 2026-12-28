import { expect, it } from "vitest";
import { Exciter } from "./exciter";
import expected from "./exciter-parity.json";

const rate = 48000, frames = 9600;
const smooth = 1 - Math.exp(-1 / (rate * .008));

/** The signal of src-tauri/src/mastering/exciter/parity.rs. */
function signal(frame: number) {
  if (frame >= frames) return new Float64Array(2);
  const sine = (hz: number) => Math.sin(2 * Math.PI * hz * frame / rate), loud = frame > frames / 2 ? .4 : .02;
  return new Float64Array([.2 * sine(220) + loud * sine(3000), .1 * sine(220) + loud * sine(4100)]);
}

/** What comes out for each frame of the signal, without the delay. */
function render(exciter: Exciter, change: (frame: number) => void = () => {}) {
  const sound = Array.from({ length: frames + exciter.delay }, (_, frame) => {
    change(frame);
    const pair = signal(frame);
    exciter.process(pair, smooth);
    return pair;
  });
  return sound.slice(exciter.delay);
}

it("sounds live as in the finished master", () => {
  const exciter = new Exciter(rate);
  exciter.configure(expected.gain, true);
  const sound = render(exciter);
  for (const [frame, [left, right]] of Object.entries(expected.samples)) {
    expect(Math.abs(sound[Number(frame)][0] - left), frame).toBeLessThan(3e-6);
    expect(Math.abs(sound[Number(frame)][1] - right), frame).toBeLessThan(3e-6);
  }
});

it("only delays while it is off", () => {
  expect(render(new Exciter(rate))).toEqual(Array.from({ length: frames }, (_, frame) => signal(frame)));
});

it("fades in on the same clock and leaves nothing behind once it is off again", () => {
  const exciter = new Exciter(rate);
  const always = new Exciter(rate);
  always.configure(expected.gain, true);
  const sound = render(exciter, frame => {
    if (frame === 2000) exciter.configure(expected.gain, false);
    if (frame === 8000) exciter.configure(0, false);
  });
  const reference = render(always);
  const distance = (frame: number, pair: Float64Array) => Math.abs(sound[frame][0] - pair[0]);
  for (let frame = 0; frame < 2000; frame++) expect(distance(frame, signal(frame))).toBe(0);
  for (let frame = 5500; frame < 6400; frame++) expect(distance(frame, reference[frame])).toBeLessThan(1e-4);
  for (let frame = frames - 1; frame > frames - 100; frame--) expect(distance(frame, signal(frame))).toBeLessThan(.02);
});
