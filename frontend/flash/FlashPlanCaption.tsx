import { InferenceGroup } from "../react/generation/InferenceGroup";
import { useI18n } from "../react/i18n";
import { TextMeter } from "../react/generation/TextMeter";
import { describedBy, type TextBudget } from "../react/generation/text-budget";
import { Switch } from "../Switch";
import { tuningText } from "./tuning-messages";
import type { FlashSettingProps } from "./types";

/** The user's own description in place of the one the model writes into its plan. */
export function FlashPlanCaption({ options, update, budget }: FlashSettingProps & { budget?: TextBudget | null }) {
  const text = tuningText(useI18n().language), given = Boolean(options.plan_caption?.trim());
  return <InferenceGroup title={text.plan_group} open={given} help={<>
    <p id="flash-plan-caption-hint">{text.plan_caption_hint}</p>
    {given && <p id="flash-plan-caption-prompt-hint">{text.plan_caption_prompt_hint}</p>}
  </>}>
    <label className="field"><span className="lbl">{text.plan_caption}</span>
      <textarea name="flash_plan_caption" rows={3} aria-describedby={describedBy("flash-plan-caption-hint", budget && "flash-plan-caption-budget")} value={options.plan_caption ?? ""}
        onChange={event => update({ plan_caption: event.currentTarget.value || undefined })} />
    </label>
    <TextMeter id="flash-plan-caption-budget" budget={budget} announce />
    {given && <Switch name="flash_plan_caption_prompt" label={text.plan_caption_prompt} checked={options.plan_caption_prompt === true}
      aria-describedby="flash-plan-caption-prompt-hint" onChange={event => update({ plan_caption_prompt: event.currentTarget.checked || undefined })} />}
  </InferenceGroup>;
}
