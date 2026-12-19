import type { Rendition } from "../types";
import type { flashText } from "./messages";
import type { FlashSampler } from "./types";

const MAX_STEPS = 100;

/** Diffusion steps per level with `midpoint`, which computes the model twice per step. */
export const qualitySteps = { fast: 8, standard: 16, high: 24, very_high: 32, ultra: 100 } as const;
export type QualityLevel = keyof typeof qualitySteps;

/** Levels for a new song. Beyond 32 steps the measured sound hardly changes any more. */
export const formLevels = ["fast", "standard", "high", "very_high"] as const satisfies QualityLevel[];
/** Levels an existing song can be rendered in again. */
export const rerenderLevels = ["standard", "high", "very_high", "ultra"] as const satisfies QualityLevel[];

/** The steps that compute the model as often as `steps` of the method `from`. `ab3` starts with one extra computation. */
export function convertSteps(steps: number, from: FlashSampler = "midpoint", to: FlashSampler = "midpoint"): number {
  if (from === to) return steps;
  const computations = { midpoint: 2 * steps, euler: steps, ab3: steps + 1 }[from];
  const converted = { midpoint: Math.round(computations / 2), euler: computations, ab3: computations - 1 }[to];
  return Math.max(1, Math.min(MAX_STEPS, converted));
}

export const levelSteps = (level: QualityLevel, sampler?: FlashSampler) => convertSteps(qualitySteps[level], "midpoint", sampler);

/** Name of a level, or the step count when it matches none. */
export function qualityName(steps: number, text: ReturnType<typeof flashText>, sampler?: FlashSampler): string {
  const level = (Object.keys(qualitySteps) as QualityLevel[]).find(name => levelSteps(name, sampler) === steps);
  return level ? text.quality_levels[level] : text.quality_steps(steps);
}

export const isRendering = ({ status }: Rendition) => status === "queued" || status === "running";
