import { useI18n } from "../react/i18n";
import { flashText } from "./messages";
import { formLevels, levelSteps } from "./quality";
import { QualityLevels } from "./QualityLevels";
import type { FlashSampler } from "./types";

/** Presets for the step count, which stays adjustable in the advanced settings. */
export function FlashQuality({ steps: value, sampler, onChange }: { steps: number; sampler?: FlashSampler; onChange: (steps: number) => void }) {
  const text = flashText(useI18n().language);
  const steps = formLevels.map(level => levelSteps(level, sampler));
  const custom = !steps.some(item => item === value);
  return <QualityLevels name="flash_quality" steps={steps} sampler={sampler} value={value} onChange={onChange}
    hint={custom ? text.quality_custom(value) : text.quality_hint} />;
}
