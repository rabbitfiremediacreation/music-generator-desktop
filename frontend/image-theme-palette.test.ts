import { expect, it } from "vitest";
import type { ImageColors } from "./image-theme-colors";
import { imageThemePalette } from "./image-theme-palette";

function rgb(hex: string): number[] {
  return [1, 3, 5].map(offset => Number.parseInt(hex.slice(offset, offset + 2), 16));
}

function mix(from: number[], to: number[], amount: number): number[] {
  return from.map((channel, i) => channel * (1 - amount) + to[i] * amount);
}

function contrast(first: number[], second: number[]): number {
  const lum = (color: number[]) => color.reduce((result, channel, i) => {
    const value = channel / 255;
    return result + [.2126, .7152, .0722][i] * (value <= .04045 ? value / 12.92 : Math.pow((value + .055) / 1.055, 2.4));
  }, .05);
  return Math.max(lum(first), lum(second)) / Math.min(lum(first), lum(second));
}

const examples: Record<string, ImageColors> = {
  white: { base: [255, 255, 255], primary: [255, 255, 255], secondary: [255, 255, 255] },
  black: { base: [0, 0, 0], primary: [0, 0, 0], secondary: [0, 0, 0] },
  gray: { base: [128, 128, 128], primary: [128, 128, 128], secondary: [128, 128, 128] },
  "red and blue": { base: [255, 0, 0], primary: [255, 0, 0], secondary: [0, 0, 255] },
  "neon green and magenta": { base: [0, 255, 0], primary: [0, 255, 0], secondary: [255, 0, 255] },
  "pale blue and orange": { base: [191, 217, 253], primary: [191, 217, 253], secondary: [218, 112, 26] },
  "olive green and warm tan": { base: [100, 119, 39], primary: [100, 119, 39], secondary: [177, 146, 125] },
};

const white = [255, 255, 255];

function brightestPhotoPixel(scrim: string): number[] {
  const [red, green, blue, shade] = scrim.match(/[\d.]+/g)!.map(Number);
  return mix(white, [red, green, blue], shade);
}

it.each(Object.entries(examples))("keeps readable contrast at every slider position with a %s palette", (_, colors) => {
  for (let balance = 0; balance <= 100; balance++) {
    const palette = imageThemePalette(colors, balance);
    const photo = brightestPhotoPixel(palette.scrim);
    const panel = rgb(palette.panel);
    const library = mix(photo, panel, .36);
    const surfaces = [photo, mix(library, white, .12), mix(panel, white, .25), rgb(palette.bg)];
    for (const background of surfaces) {
      for (const role of ["text", "muted", "accent", "accent2", "error", "warning", "success"] as const) {
        expect(contrast(rgb(palette[role]), background), `${role} at ${balance}`).toBeGreaterThanOrEqual(4.5);
      }
      expect(contrast(rgb(palette.border), background), `border at ${balance}`).toBeGreaterThanOrEqual(3);
    }
    const fill = rgb(palette.fill);
    expect(contrast(fill, rgb(palette.bg))).toBeGreaterThanOrEqual(4.5);
    expect(contrast(fill, mix(panel, white, .13))).toBeGreaterThanOrEqual(3);
  }
});

it("keeps the olive and warm accents visibly distinct across the slider", () => {
  for (let balance = 0; balance <= 100; balance++) {
    const palette = imageThemePalette(examples["olive green and warm tan"], balance);
    const [panelRed, panelGreen, panelBlue] = rgb(palette.panel);
    expect(panelGreen - Math.max(panelRed, panelBlue)).toBeGreaterThanOrEqual(2);
    const [greenRed, greenGreen, greenBlue] = rgb(palette.accent);
    const [warmRed, warmGreen, warmBlue] = rgb(palette.accent2);
    expect(greenGreen - greenRed).toBeGreaterThanOrEqual(12);
    expect(warmRed - warmGreen).toBeGreaterThanOrEqual(16);
    expect(warmBlue - greenBlue).toBeGreaterThanOrEqual(22);
  }
});

it("uses different lightness levels for the two accents in monochrome images", () => {
  const palette = imageThemePalette(examples.white, 0);
  expect(rgb(palette.accent2)[0] - rgb(palette.accent)[0]).toBeGreaterThanOrEqual(12);
});

it("trades closeness to the image colors for higher contrast", () => {
  const colors = examples["red and blue"];
  const closer = imageThemePalette(colors, 0);
  const stronger = imageThemePalette(colors, 100);
  const distanceFromPrimary = (fill: string) => rgb(fill).reduce((distance, channel, i) =>
    distance + (channel - colors.primary[i]) ** 2, 0);
  expect(distanceFromPrimary(closer.fill)).toBeLessThan(distanceFromPrimary(stronger.fill));
  expect(contrast(rgb(stronger.text), brightestPhotoPixel(stronger.scrim)))
    .toBeGreaterThan(contrast(rgb(closer.text), brightestPhotoPixel(closer.scrim)));
});
