import type { CyberScene } from "./settings";

interface SceneTraits {
  /** 0 is a picture, the others are drawn by the shader: 1 the data grid, 2 the night drive, 3 the sea of sound. */
  kind: 0 | 1 | 2 | 3;
  /** Height of the wet floor in the picture. */
  floorLine: number;
  /** 1 under the open sky, with rain, lightning and air traffic. 0 under a roof. */
  openAir: number;
  /** 1 with the level meter in front. 0 where the scene itself shows the spectrum. */
  meter: number;
}

export const sceneTraits: Record<CyberScene, SceneTraits> = {
  skyline: { kind: 0, floorLine: .22, openAir: 1, meter: 1 },
  market: { kind: 0, floorLine: .25, openAir: 1, meter: 1 },
  station: { kind: 0, floorLine: .22, openAir: 1, meter: 1 },
  soundwall: { kind: 0, floorLine: .2, openAir: 0, meter: 1 },
  loft: { kind: 0, floorLine: .2, openAir: 0, meter: 1 },
  grid: { kind: 1, floorLine: 0, openAir: 0, meter: 1 },
  drive: { kind: 2, floorLine: 0, openAir: 1, meter: 1 },
  sea: { kind: 3, floorLine: 0, openAir: 0, meter: 0 },
};

const between = (from: number, to: number, share: number) => from + (to - from) * share;

/** Weather and floor move over gradually while one scene replaces the other. */
export function blendTraits(leaving: CyberScene, current: CyberScene, change: number): Omit<SceneTraits, "kind"> {
  const from = sceneTraits[leaving], to = sceneTraits[current];
  return {
    floorLine: between(from.floorLine, to.floorLine, change),
    openAir: between(from.openAir, to.openAir, change),
    meter: between(from.meter, to.meter, change),
  };
}
