import { Switch } from "./Switch";
import { InferenceGroup } from "./react/generation/InferenceGroup";
import { InferenceSlider } from "./react/generation/InferenceSlider";
import {
  CODEBOOK_STAGES,
  DEFAULT_DECODING_STEPS,
  DEFAULT_MAX_CFG_COEF,
  DEFAULT_MIN_CFG_COEF,
  DEFAULT_TEMPERATURE,
  DEFAULT_TOP_K,
  DEFAULT_TOP_P,
  MAX_CFG,
  MAX_STAGE_STEPS,
  MAX_TEMPERATURE,
  SPAN_ARRANGEMENTS,
  defaults,
  magnetText,
  type MagnetEffective,
  type SpanArrangement,
} from "./magnet-small";
import "./magnet-small-fields.css";

export function MagnetSmallFields({ values, onChange, language, embedded = false }: {
  values: MagnetEffective;
  onChange: (values: MagnetEffective) => void;
  language: string; embedded?: boolean;
}) {
  const t = magnetText(language);
  const stages = values.decoding_steps.length === CODEBOOK_STAGES ? values.decoding_steps : [...DEFAULT_DECODING_STEPS];
  const sampling =
    <div className="inference-grid">
      <Switch name="use_sampling" label={t.use_sampling} checked={values.use_sampling}
        onChange={event => onChange({ ...values, use_sampling: event.currentTarget.checked })} />
      <InferenceSlider name="temperature" size="S" label={t.temperature} min={0} max={MAX_TEMPERATURE} step={0.25} defaultValue={DEFAULT_TEMPERATURE}
        value={values.temperature} onChange={temperature => onChange({ ...values, temperature })} />
      <InferenceSlider name="top_p" size="S" label={t.top_p} min={0} max={1} step={0.05} defaultValue={DEFAULT_TOP_P}
        value={values.top_p} onChange={top_p => onChange({ ...values, top_p })} />
      <InferenceSlider name="top_k" size="L" label={t.top_k} min={0} max={1024} exactMax={2_147_483_647} step={1} defaultValue={DEFAULT_TOP_K}
        value={values.top_k} onChange={top_k => onChange({ ...values, top_k })} />
      <InferenceSlider name="max_cfg_coef" size="M" label={t.max_cfg_coef} min={0} max={MAX_CFG} step={0.5} defaultValue={DEFAULT_MAX_CFG_COEF}
        value={values.max_cfg_coef} onChange={max_cfg_coef => onChange({ ...values, max_cfg_coef })} />
      <InferenceSlider name="min_cfg_coef" size="M" label={t.min_cfg_coef} min={0} max={MAX_CFG} step={0.5} defaultValue={DEFAULT_MIN_CFG_COEF}
        value={values.min_cfg_coef} onChange={min_cfg_coef => onChange({ ...values, min_cfg_coef })} />
    </div>;
  const decoding = <>
    <div className="inference-grid">
      {stages.map((step, index) => <InferenceSlider key={index} name={`decoding_step_${index + 1}`} size="S" label={t.stage(index)} min={1} max={MAX_STAGE_STEPS} step={1}
        defaultValue={DEFAULT_DECODING_STEPS[index]} value={step}
        onChange={value => onChange({ ...values, decoding_steps: stages.map((current, stage) => stage === index ? value : current) })} />)}
    </div>
    <label className="field">
      <span className="lbl">{t.span_arrangement}</span>
      <select value={values.span_arrangement} onChange={event => onChange({ ...values, span_arrangement: event.currentTarget.value as SpanArrangement })}>
        {SPAN_ARRANGEMENTS.map(span => <option key={span} value={span}>{t[span]}</option>)}
      </select>
    </label>
  </>;
  if (embedded) return <div className="inference-settings-groups">
    <InferenceGroup title="Sampling" open>{sampling}</InferenceGroup>
    <InferenceGroup title={t.decoding_steps}>{decoding}</InferenceGroup>
  </div>;
  return <details className="magnet-small-fields">
    <summary>{t.settings}</summary>{sampling}
    <p className="small">{t.decoding_steps}</p>
    {decoding}
    <button className="sek secondary" type="button" name="magnet_small_defaults" onClick={() => onChange(defaults())}>{t.reset}</button>
  </details>;
}
