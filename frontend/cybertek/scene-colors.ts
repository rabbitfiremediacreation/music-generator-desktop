export type Rgb = readonly [number, number, number];
export type SceneColors = Record<"base" | "neonA" | "neonB" | "neonC" | "neonD", Rgb>;

const fadePerSecond = 2.5;

function cssColor(property: string): Rgb {
  const hex = parseInt(getComputedStyle(document.documentElement).getPropertyValue(property).trim().slice(1), 16) || 0;
  return [(hex >> 16 & 255) / 255, (hex >> 8 & 255) / 255, (hex & 255) / 255];
}

export const readSceneColors = (): SceneColors => ({
  base: cssColor("--bg"),
  neonA: cssColor("--cyber-light-a"), neonB: cssColor("--cyber-light-b"),
  neonC: cssColor("--cyber-light-c"), neonD: cssColor("--cyber-light-d"),
});

/** Move the shown colors a step towards the target, so that a change of colors glows over instead of jumping. */
export function fadeColors(shown: SceneColors, target: SceneColors, elapsed: number): SceneColors {
  const step = 1 - Math.exp(-elapsed * fadePerSecond);
  const fade = (name: keyof SceneColors) => shown[name].map((value, index) => value + (target[name][index] - value) * step) as unknown as Rgb;
  return { base: fade("base"), neonA: fade("neonA"), neonB: fade("neonB"), neonC: fade("neonC"), neonD: fade("neonD") };
}
