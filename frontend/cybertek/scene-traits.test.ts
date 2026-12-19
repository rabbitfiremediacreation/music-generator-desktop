import { expect, it } from "vitest";
import { blendTraits } from "./scene-traits";

it("lets the weather fade while an indoor scene replaces an outdoor one", () => {
  expect(blendTraits("market", "grid", 0)).toEqual({ floorLine: .25, openAir: 1, meter: 1 });
  expect(blendTraits("market", "grid", .5)).toEqual({ floorLine: .125, openAir: .5, meter: 1 });
  expect(blendTraits("market", "grid", 1)).toEqual({ floorLine: 0, openAir: 0, meter: 1 });
});

it("shows no level meter over the sea of sound", () => {
  expect(blendTraits("skyline", "sea", 1).meter).toBe(0);
});
