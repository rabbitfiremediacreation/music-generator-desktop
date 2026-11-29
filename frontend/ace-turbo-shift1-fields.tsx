import { Slider } from "./react/generation/Slider";
import {
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_LM_CFG_SCALE,
  DEFAULT_SHIFT,
  ENGINE_AUTO_SHIFT,
  defaults,
  type AceTurboShift1EditorValues,
} from "./ace-turbo-shift1";

/** Family-specific Advanced extras. Iterations and variance stay on the shared ACE controls. */
export function AceTurboShift1Fields({ values, update }: {
  values: AceTurboShift1EditorValues;
  update: (patch: Partial<AceTurboShift1EditorValues>) => void;
}) {
  return <div className="ace-turbo-shift1-fields">
    <div className="field adv">
      <span className="lbl" title="Pinned ace-server auto-sets 1.0. Values above 1.0 only warn on turbo; CFG is distilled in.">Guidance</span>
      <Slider name="guidance_scale" label="Guidance" value={values.guidance_scale} min={0.5} max={5} step={0.1}
        onChange={guidance_scale => update({ guidance_scale })} />
    </div>
    <div className="field adv">
      <span className="lbl" title={`SHIFT1 training uses 1.0. Omitting the field makes the pinned turbo runner use ${ENGINE_AUTO_SHIFT}.`}>Shift</span>
      <Slider name="shift" label="Shift" value={values.shift} min={1} max={5} step={0.1}
        onChange={shift => update({ shift })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Language-model classifier-free guidance. Unused for cover/lego.">LM CFG</span>
      <Slider name="lm_cfg_scale" label="LM CFG" value={values.lm_cfg_scale} min={0.5} max={5} step={0.1}
        onChange={lm_cfg_scale => update({ lm_cfg_scale })} />
    </div>
    <button type="button" className="sek" name="ace_turbo_shift1_defaults" onClick={() => update({ ...defaults(), restoreModelDefaults: true })}>
      Model default
    </button>
    <span className="small">{DEFAULT_GUIDANCE_SCALE} / {DEFAULT_SHIFT} / {DEFAULT_LM_CFG_SCALE}</span>
  </div>;
}
