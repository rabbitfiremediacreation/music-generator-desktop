import type { Rendition } from "../types";
import type { flashText } from "./messages";

/** Diffusion steps per level. */
export const qualitySteps = { fast: 8, standard: 16, high: 24, very_high: 32, ultra: 100 } as const;
export type QualityLevel = keyof typeof qualitySteps;

/** Levels for a new song. Beyond 32 steps the measured sound hardly changes any more. */
export const formLevels = ["fast", "standard", "high", "very_high"] as const satisfies QualityLevel[];
/** Levels an existing song can be rendered in again. */
export const rerenderLevels = ["standard", "high", "very_high", "ultra"] as const satisfies QualityLevel[];

/** Name of a level, or the step count when it matches none. */
export function qualityName(steps: number, text: ReturnType<typeof flashText>): string {
  const level = (Object.keys(qualitySteps) as QualityLevel[]).find(name => qualitySteps[name] === steps);
  return level ? text.quality_levels[level] : text.quality_steps(steps);
}

export const isRendering = ({ status }: Rendition) => status === "queued" || status === "running";
