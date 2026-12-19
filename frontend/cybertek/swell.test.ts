import { expect, it } from "vitest";
import { Swell } from "./swell";

const curve = (value: number) => new Float32Array(8).fill(value);

it("lifts beats to the crest and lowers the moments between them, also in quiet songs", () => {
  for (const volume of [1, .3]) {
    const swell = new Swell();
    const lifts = Array.from({ length: 12 }, (_, index) => swell.lift(curve(index % 4 ? volume * .7 : volume)));
    expect(lifts[8]).toBeGreaterThan(.65);
    expect(lifts[9]).toBeLessThan(lifts[8]);
    expect(lifts[11]).toBeLessThan(.4);
  }
});

it("keeps steady sound at a medium height", () => {
  const swell = new Swell();
  const lifts = Array.from({ length: 9 }, () => swell.lift(curve(.5)));
  expect(lifts.at(-1)).toBeCloseTo(.6, 1);
});
