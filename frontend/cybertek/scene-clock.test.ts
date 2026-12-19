import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { SceneClock } from "./scene-clock";

let callback: FrameRequestCallback | undefined;
const draw = vi.fn();

/** Run a 60 Hz display for one second. */
function play(from = 0) {
  for (let frame = 1; frame <= 60; frame++) callback?.(from + frame * 1000 / 60);
}

beforeEach(() => {
  draw.mockReset();
  vi.spyOn(performance, "now").mockReturnValue(0);
  vi.stubGlobal("requestAnimationFrame", (next: FrameRequestCallback) => { callback = next; return 1; });
  vi.stubGlobal("cancelAnimationFrame", () => { callback = undefined; });
});
afterEach(() => { vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it.each([["full", 30, 1], ["calm", 20, .4]] as const)("draws %s motion at %i frames per second", (motion, frames, speed) => {
  const clock = new SceneClock(draw);
  clock.redraw();
  const start = draw.mock.lastCall![0] as number;
  clock.run(motion);
  play();
  expect(draw).toHaveBeenCalledTimes(frames + 1);
  expect(draw.mock.lastCall![0]).toBeCloseTo(start + speed);
});

it("draws a single picture without motion and continues from there", () => {
  const clock = new SceneClock(draw);
  clock.run("full");
  play();
  const [seconds] = draw.mock.lastCall!;
  clock.run("off");
  play(1000);
  expect(draw.mock.lastCall).toEqual([seconds, 0]);
  expect(callback).toBeUndefined();
});
