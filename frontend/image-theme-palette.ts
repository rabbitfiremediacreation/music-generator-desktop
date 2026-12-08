import { rgbHex, type ImageColors, type Rgb } from "./image-theme-colors";

const white: Rgb = [255, 255, 255];

export const defaultImageThemeBalance = 50;

export function normalizeImageThemeBalance(value: number): number {
  return Number.isFinite(value) ? Math.max(0, Math.min(100, Math.round(value))) : defaultImageThemeBalance;
}

function mix(from: Rgb, to: Rgb, amount: number): Rgb {
  const channel = (i: 0 | 1 | 2) => Math.round(from[i] + (to[i] - from[i]) * amount);
  return [channel(0), channel(1), channel(2)];
}

function luminance([red, green, blue]: Rgb): number {
  const linear = (channel: number) => {
    const value = channel / 255;
    return value <= .04045 ? value / 12.92 : ((value + .055) / 1.055) ** 2.4;
  };
  return .2126 * linear(red) + .7152 * linear(green) + .0722 * linear(blue);
}

/** Lighten in sRGB until the resulting color satisfies the WCAG contrast ratio. */
function lightenForContrast(color: Rgb, backgroundLuminance: number, ratio: number): Rgb {
  const target = (backgroundLuminance + .05) * ratio - .05;
  for (let step = 0; step < 50; step++) {
    const candidate = mix(color, white, step / 50);
    if (luminance(candidate) >= target) return candidate;
  }
  return white;
}

/** Increase chroma along the source hue before finding a readable lightness. */
function accentSeed(color: Rgb, strength: number): Rgb {
  const [red, green, blue] = color;
  const min = Math.min(red, green, blue);
  const chroma = Math.max(red, green, blue) - min;
  if (chroma < 12) return color;
  const vivid = (channel: number) => Math.round((channel - min) * 255 / chroma);
  return mix(color, [vivid(red), vivid(green), vivid(blue)], strength);
}

/** Carry the dominant hue into dark surfaces while bounding their brightest channel. */
function tintedSurface([red, green, blue]: Rgb, floor: number, tint: number): Rgb {
  const min = Math.min(red, green, blue);
  const scale = tint / Math.max(72, Math.max(red, green, blue) - min);
  const channel = (value: number) => Math.round(floor + (value - min) * scale);
  return [channel(red), channel(green), channel(blue)];
}

export const imageThemeRoles = ["bg", "panel", "border", "text", "muted", "accent", "accent2", "fill", "error", "warning", "success", "scrim"] as const;

/** Increase the scrim and contrast targets as the palette moves away from the source colors. */
export function imageThemePalette(
  { base, primary, secondary }: ImageColors,
  balance = defaultImageThemeBalance,
): Record<typeof imageThemeRoles[number], string> {
  const strength = normalizeImageThemeBalance(balance) / 100;
  const extraContrast = Math.max(0, strength * 2 - 1);
  const imageShade = Math.round((.71 + .06 * strength + .08 * strength ** 2) * 1000) / 1000;
  const textContrast = 4.7 + 1.8 * extraContrast;
  const tint = mix(base, primary, .45);
  const bg = tintedSurface(primary, 14, 16 - 8 * strength);
  const panel = tintedSurface(primary, 23, 24 - 12 * strength);
  // Bound the photo by a white pixel, then allow for the translucent library panel and highlighted controls.
  const photo = mix(bg, white, 1 - imageShade);
  const library = mix(mix(photo, panel, .36), white, .12);
  const control = mix(panel, white, .25);
  const brightest = Math.max(luminance(photo), luminance(library), luminance(control));
  const readable = (color: Rgb) => rgbHex(lightenForContrast(color, brightest, textContrast));
  const fillColor = mix(primary, [144, 144, 144], .04 + .44 * strength);
  const readableFill = lightenForContrast(fillColor, luminance(bg), 5 + .8 * extraContrast);
  const accentContrast = 4.68 + .42 * extraContrast;
  const accentStrength = .70 - .22 * strength;
  const singleHue = primary.every((channel, index) => channel === secondary[index]);
  const primarySeed = accentSeed(primary, accentStrength);
  const accent = lightenForContrast(singleHue ? mix(primarySeed, [0, 0, 0], .24) : primarySeed, brightest, accentContrast);
  const accent2 = singleHue ? mix(accent, white, .60) : lightenForContrast(accentSeed(secondary, accentStrength), brightest, accentContrast);

  return {
    bg: rgbHex(bg),
    panel: rgbHex(panel),
    border: rgbHex(lightenForContrast(mix(panel, tint, .25), brightest, 3.1 + .7 * extraContrast)),
    text: readable(mix(tint, [248, 248, 250], .94)),
    muted: readable(mix(tint, [208, 208, 210], .88)),
    accent: rgbHex(accent),
    accent2: rgbHex(accent2),
    fill: rgbHex(lightenForContrast(readableFill, luminance(mix(panel, white, .13)), 3.1)),
    error: readable([255, 131, 137]),
    warning: readable([243, 201, 133]),
    success: readable([133, 220, 176]),
    scrim: `rgb(${bg.join(" ")} / ${imageShade})`,
  };
}
