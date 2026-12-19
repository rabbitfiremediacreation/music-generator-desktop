import { InferenceGroup } from "../react/generation/InferenceGroup";
import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import { MAX_PLAN_CAPTION } from "./plan-caption";
import { tuningText } from "./tuning-messages";
import type { FlashSettingProps } from "./types";

/** The user's own description in place of the one the model writes into its plan. */
export function FlashPlanCaption({ options, update }: FlashSettingProps) {
  const text = tuningText(useI18n().language), given = Boolean(options.plan_caption?.trim());
  return <InferenceGroup title={text.plan_group} open={given}>
    <label className="field"><span className="lbl">{text.plan_caption}</span>
      <textarea name="flash_plan_caption" rows={3} maxLength={MAX_PLAN_CAPTION} aria-describedby="flash-plan-caption-hint" value={options.plan_caption ?? ""}
        onChange={event => update({ plan_caption: event.currentTarget.value || undefined })} />
    </label>
    <p className="small" id="flash-plan-caption-hint">{text.plan_caption_hint}</p>
    {given && <>
      <Switch name="flash_plan_caption_prompt" label={text.plan_caption_prompt} checked={options.plan_caption_prompt === true}
        aria-describedby="flash-plan-caption-prompt-hint" onChange={event => update({ plan_caption_prompt: event.currentTarget.checked || undefined })} />
      <p className="small" id="flash-plan-caption-prompt-hint">{text.plan_caption_prompt_hint}</p>
    </>}
  </InferenceGroup>;
}
