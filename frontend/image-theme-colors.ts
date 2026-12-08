export type Rgb = readonly [number, number, number];
export type ImageColors = { base: Rgb; primary: Rgb; secondary: Rgb };
export type ImageColorSwatch = { color: Rgb; share: number };

type ColorGroup = { weight: number; sum: [number, number, number] };
const hueGroups = 24;

function colorGroupIndex(red: number, green: number, blue: number): number {
  const max = Math.max(red, green, blue);
  const chroma = max - Math.min(red, green, blue);
  if (chroma < Math.max(12, .09 * max)) {
    const lightness = (red + green + blue) / 3;
    if (lightness < 64) return -3;
    return lightness < 176 ? -2 : -1;
  }
  let hue = (blue - red) / chroma + 2;
  if (max === red) hue = (green - blue) / chroma;
  else if (max === blue) hue = (red - green) / chroma + 4;
  return (Math.round(hue * (hueGroups / 6)) + hueGroups) % hueGroups;
}

function average({ sum, weight }: ColorGroup): Rgb {
  return [Math.round(sum[0] / weight), Math.round(sum[1] / weight), Math.round(sum[2] / weight)];
}

/** Merge neighboring hues around each peak so small hue changes do not split a prominent color. */
function mergeHueGroups(groups: Map<number, ColorGroup>): ColorGroup[] {
  const hues = [...groups].filter(([index]) => index >= 0).sort((a, b) => b[1].weight - a[1].weight);
  const merged: ColorGroup[] = [];
  for (const [index, group] of hues) {
    if (!groups.delete(index)) continue;
    for (const neighbor of [(index + hueGroups - 1) % hueGroups, (index + 1) % hueGroups]) {
      const adjacent = groups.get(neighbor);
      if (!adjacent) continue;
      group.weight += adjacent.weight;
      group.sum[0] += adjacent.sum[0];
      group.sum[1] += adjacent.sum[1];
      group.sum[2] += adjacent.sum[2];
      groups.delete(neighbor);
    }
    merged.push(group);
  }
  return merged.sort((a, b) => b.weight - a.weight);
}

/** Estimate color coverage from the visible pixels and keep a compact palette of prominent colors. */
export function analyzeImageColors(pixels: Uint8ClampedArray): { colors: ImageColors; swatches: ImageColorSwatch[] } | null {
  const groups = new Map<number, ColorGroup>();
  let total = 0;
  for (let i = 0; i < pixels.length; i += 4) {
    const opacity = pixels[i + 3];
    if (!opacity) continue;
    const red = pixels[i];
    const green = pixels[i + 1];
    const blue = pixels[i + 2];
    const index = colorGroupIndex(red, green, blue);
    let group = groups.get(index);
    if (!group) {
      group = { weight: 0, sum: [0, 0, 0] };
      groups.set(index, group);
    }
    group.sum[0] += red * opacity;
    group.sum[1] += green * opacity;
    group.sum[2] += blue * opacity;
    group.weight += opacity;
    total += opacity;
  }
  if (!total) return null;

  const hues = mergeHueGroups(groups);
  const ranked = [...hues, ...groups.values()].sort((a, b) => b.weight - a.weight);
  const base = average(ranked[0]);
  const [first, second] = hues.filter(group => group.weight >= total * .025);
  const primary = first ? average(first) : base;
  const secondary = second ? average(second) : primary;
  const swatches = ranked.filter(group => group.weight >= total * .02).slice(0, 6)
    .map(group => ({ color: average(group), share: group.weight / total }));
  return { colors: { base, primary, secondary }, swatches };
}

export function rgbHex([red, green, blue]: Rgb): string {
  return `#${[red, green, blue].map(value => value.toString(16).padStart(2, "0")).join("")}`;
}
