import { InferenceGroup } from "../react/generation/InferenceGroup";
import { InferenceSlider } from "../react/generation/InferenceSlider";
import { useI18n } from "../react/i18n";
import { CREATIVITY_MARKS, creativityOf, samplingDefaults, samplingRanges, samplingStages, samplingValues, withCreativity, withSampling } from "./sampling";
import { tuningText } from "./tuning-messages";
import type { FlashSettingProps } from "./types";

/** The main form controls all three temperatures together. */
export function FlashCreativity({ options: { sampling }, update }: FlashSettingProps) {
  const text = tuningText(useI18n().language), creativity = creativityOf(sampling);
  return <>
    <InferenceSlider name="flash_creativity" label={text.creativity} title={text.creativity_hint} min={-CREATIVITY_MARKS} max={CREATIVITY_MARKS} defaultValue={0}
      value={creativity} onChange={value => update({ sampling: withCreativity(sampling, value) })} />
    {creativity === undefined && <p className="small" role="status">{text.creativity_custom}</p>}
  </>;
}

/** Advanced controls edit the same sampling settings one stage at a time. */
export function FlashSamplingFields({ options: { sampling }, update }: FlashSettingProps) {
  const text = tuningText(useI18n().language);
  return <InferenceGroup title={text.creativity_group} help={samplingValues.map(name =>
    <p key={name}><strong>{text.values[name]}</strong> · {text.value_hints[name]}</p>)}>
    {samplingStages.map(stage => <InferenceGroup key={stage} title={text.stages[stage]}>
      <div className="inference-grid">
        {samplingValues.map(name => <InferenceSlider key={name} name={`flash_${stage}_${name}`} label={text.values[name]} title={text.value_hints[name]}
          size="S" {...samplingRanges[name]} defaultValue={samplingDefaults[stage][name]} value={sampling?.[stage]?.[name]}
          onChange={value => update({ sampling: withSampling(sampling, stage, { [name]: value }) })} />)}
      </div>
    </InferenceGroup>)}
  </InferenceGroup>;
}
