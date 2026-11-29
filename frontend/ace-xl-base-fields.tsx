import { Slider } from "./react/generation/Slider";
import {
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_LM_CFG_SCALE,
  DEFAULT_SHIFT,
  defaults,
  type AceXlBaseEditorValues,
} from "./ace-xl-base";

/** Family-specific Advanced extras. Iterations and variance stay on the shared ACE controls. */
export function AceXlBaseFields({ values, update }: {
  values: AceXlBaseEditorValues;
  update: (patch: Partial<AceXlBaseEditorValues>) => void;
}) {
  return <div className="ace-xl-base-fields">
    <div className="field adv">
      <span className="lbl" title="Official XL-BASE CFG is 7. Omitting this field makes ace-server use 1.0 and disable CFG.">Guidance</span>
      <Slider name="guidance_scale" label="Guidance" value={values.guidance_scale} min={1} max={15} step={0.1}
        onChange={guidance_scale => update({ guidance_scale })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Official XL-BASE flow shift is 3. Omitting this field makes ace-server use 1.0.">Shift</span>
      <Slider name="shift" label="Shift" value={values.shift} min={1} max={5} step={0.1}
        onChange={shift => update({ shift })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Language-model classifier-free guidance. Unused for cover, repaint and extract.">LM CFG</span>
      <Slider name="lm_cfg_scale" label="LM CFG" value={values.lm_cfg_scale} min={0.5} max={5} step={0.1}
        onChange={lm_cfg_scale => update({ lm_cfg_scale })} />
    </div>
    <button type="button" className="sek" name="ace_xl_base_defaults" onClick={() => update({ ...defaults(), restoreModelDefaults: true })}>
      Model default
    </button>
    <span className="small">{DEFAULT_GUIDANCE_SCALE} / {DEFAULT_SHIFT} / {DEFAULT_LM_CFG_SCALE}</span>
  </div>;
}
