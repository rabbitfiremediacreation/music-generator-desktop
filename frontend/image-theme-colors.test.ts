import { expect, it } from "vitest";
import { analyzeImageColors, rgbHex } from "./image-theme-colors";

it("groups shades of the same hue and ignores transparent pixels", () => {
  const pixels = new Uint8ClampedArray([
    ...Array(12).fill([4, 26, 70, 255]).flat(),
    ...Array(12).fill([8, 54, 144, 255]).flat(),
    ...Array(10).fill([225, 87, 35, 255]).flat(),
    ...Array(32).fill([50, 230, 70, 0]).flat(),
  ]);
  expect(analyzeImageColors(pixels)).toEqual({
    colors: { base: [6, 40, 107], primary: [6, 40, 107], secondary: [225, 87, 35] },
    swatches: [{ color: [6, 40, 107], share: 24 / 34 }, { color: [225, 87, 35], share: 10 / 34 }],
  });
  expect(analyzeImageColors(new Uint8ClampedArray([50, 230, 70, 0]))).toBeNull();
});

it("keeps neutral shades in the palette and uses the most prominent chromatic area for accents", () => {
  const gray = [128, 128, 128, 255];
  const orange = [220, 154, 20, 255];
  expect(analyzeImageColors(new Uint8ClampedArray(gray))?.colors).toEqual({ base: gray.slice(0, 3), primary: gray.slice(0, 3), secondary: gray.slice(0, 3) });
  const pixels = new Uint8ClampedArray([...Array(16).fill(gray).flat(), ...orange]);
  expect(analyzeImageColors(pixels)?.colors).toEqual({ base: gray.slice(0, 3), primary: orange.slice(0, 3), secondary: orange.slice(0, 3) });
});

it("counts neighboring greens together even when each individual hue is less common", () => {
  const pixels = new Uint8ClampedArray([
    ...Array(10).fill([98, 98, 34, 255]).flat(),
    ...Array(15).fill([94, 114, 34, 255]).flat(),
    ...Array(12).fill([74, 114, 34, 255]).flat(),
    ...Array(27).fill([200, 156, 112, 255]).flat(),
    ...Array(30).fill([22, 22, 22, 255]).flat(),
    ...Array(6).fill([230, 230, 230, 255]).flat(),
  ]);
  const { colors, swatches } = analyzeImageColors(pixels)!;
  expect(rgbHex(colors.primary)).toBe("#596e22");
  expect(rgbHex(colors.secondary)).toBe("#c89c70");
  expect(swatches.map(swatch => swatch.share)).toEqual([.37, .30, .27, .06]);
});
