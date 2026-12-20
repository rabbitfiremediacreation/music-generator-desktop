import { InferenceSlider } from "../react/generation/InferenceSlider";
import { useI18n } from "../react/i18n";
import { tuningText } from "./tuning-messages";
import type { FlashSettingProps } from "./types";

/** Moves the sung voice of a given score. */
export function FlashOctaves({ options, update }: FlashSettingProps) {
  const text = tuningText(useI18n().language);
  return <InferenceSlider name="flash_octaves" size="S" label={text.octaves} title={text.octaves_hint} min={-2} max={2} defaultValue={0}
    value={options.score_octaves} onChange={octaves => update({ score_octaves: octaves || undefined })} />;
}
