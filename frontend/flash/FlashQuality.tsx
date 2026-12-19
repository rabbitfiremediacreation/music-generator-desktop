import { useI18n } from "../react/i18n";
import { flashText } from "./messages";
import { formLevels, qualitySteps } from "./quality";
import { QualityLevels } from "./QualityLevels";

const steps = formLevels.map(level => qualitySteps[level]);

/** Presets for the step count, which stays adjustable in the advanced settings. */
export function FlashQuality({ steps: value, onChange }: { steps: number; onChange: (steps: number) => void }) {
  const text = flashText(useI18n().language);
  const custom = !steps.some(item => item === value);
  return <QualityLevels name="flash_quality" steps={steps} value={value} onChange={onChange}
    hint={custom ? text.quality_custom(value) : text.quality_hint} />;
}
