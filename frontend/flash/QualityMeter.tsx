import { formLevels, levelSteps } from "./quality";
import type { FlashSampler } from "./types";

const levels = [...formLevels, "ultra"] as const;

export function QualityMeter({ steps, sampler }: { steps: number; sampler?: FlashSampler }) {
  return <svg aria-hidden="true" width="18" height="14" viewBox="0 0 18 14" fill="currentColor">
    {levels.map((level, index) => {
      const height = 4 + index * 2.5;
      return <rect key={level} x={index * 3.75} y={14 - height} width="2.75" height={height} rx=".7" opacity={steps >= levelSteps(level, sampler) ? 1 : .22} />;
    })}
  </svg>;
}
