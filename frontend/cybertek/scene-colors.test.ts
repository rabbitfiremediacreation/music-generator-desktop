import { expect, it } from "vitest";
import { fadeColors, type Rgb, type SceneColors } from "./scene-colors";

const all = (color: Rgb): SceneColors => ({ base: color, neonA: color, neonB: color, neonC: color, neonD: color });

it("glows over to the new colors and arrives there", () => {
  const black = all([0, 0, 0]), target = all([1, .5, 0]);
  expect(fadeColors(black, target, 0)).toEqual(black);
  const halfway = fadeColors(black, target, .3).neonD;
  expect(halfway[0]).toBeGreaterThan(.4);
  expect(halfway[0]).toBeLessThan(.7);
  expect(fadeColors(black, target, 10).neonA[0]).toBeCloseTo(1);
});
