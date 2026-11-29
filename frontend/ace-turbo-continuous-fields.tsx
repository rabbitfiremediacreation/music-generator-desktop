import { Slider } from "./react/generation/Slider";
import {
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_LM_CFG_SCALE,
  RECOMMENDED_CUSTOM_TIMESTEPS,
  defaults,
  type AceTurboContinuousEditorValues,
} from "./ace-turbo-continuous";

/** Family-specific Advanced extras. Iterations and variance stay on the shared ACE controls. */
export function AceTurboContinuousFields({ values, update }: {
  values: AceTurboContinuousEditorValues;
  update: (patch: Partial<AceTurboContinuousEditorValues>) => void;
}) {
  return <div className="ace-turbo-continuous-fields">
    <div className="field adv">
      <span className="lbl" title="Pinned ace-server auto-sets 1.0. Turbo-continuous is CFG-distilled; values above 1.0 warn in the runner.">Guidance</span>
      <Slider name="guidance_scale" label="Guidance" value={values.guidance_scale} min={0.5} max={5} step={0.1}
        onChange={guidance_scale => update({ guidance_scale })} />
    </div>
    <label className="field adv">
      <span className="lbl" title="Optional descending CSV from 1 to 0. Overrides iterations and the runner's auto shift. Leave empty to keep the continuous checkpoint's internal shift range.">Custom timesteps</span>
      <input name="custom_timesteps" value={values.custom_timesteps} placeholder={RECOMMENDED_CUSTOM_TIMESTEPS}
        onChange={event => update({ custom_timesteps: event.currentTarget.value })} />
    </label>
    <div className="field adv">
      <span className="lbl" title="Language-model classifier-free guidance. Unused for cover/lego.">LM CFG</span>
      <Slider name="lm_cfg_scale" label="LM CFG" value={values.lm_cfg_scale} min={0.5} max={5} step={0.1}
        onChange={lm_cfg_scale => update({ lm_cfg_scale })} />
    </div>
    <button type="button" className="sek" name="ace_turbo_continuous_defaults" onClick={() => update({ ...defaults(), restoreModelDefaults: true })}>
      Model default
    </button>
    <span className="small">{DEFAULT_GUIDANCE_SCALE} / {DEFAULT_LM_CFG_SCALE}</span>
  </div>;
}
