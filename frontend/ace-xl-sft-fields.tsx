import { Switch } from "./Switch";
import { Slider } from "./react/generation/Slider";
import {
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_LM_CFG_SCALE,
  DEFAULT_SHIFT,
  defaults,
  type AceXlSftEditorValues,
} from "./ace-xl-sft";

/** Family-specific Advanced extras. Iterations and variance stay on the shared ACE controls. */
export function AceXlSftFields({ values, update }: {
  values: AceXlSftEditorValues;
  update: (patch: Partial<AceXlSftEditorValues>) => void;
}) {
  return <div className="ace-xl-sft-fields">
    <div className="field adv">
      <span className="lbl" title="Pinned ace-server auto-sets 1.0 for non-turbo SFT/XL. Zero means auto.">Guidance</span>
      <Slider name="guidance_scale" label="Guidance" value={values.guidance_scale} min={0.5} max={5} step={0.1}
        onChange={guidance_scale => update({ guidance_scale })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Pinned ace-server auto-sets 1.0 for XL-SFT. Turbo families use 3.0.">Shift</span>
      <Slider name="shift" label="Shift" value={values.shift} min={0.5} max={5} step={0.1}
        onChange={shift => update({ shift })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Language-model classifier-free guidance. Unused for cover/lego.">LM CFG</span>
      <Slider name="lm_cfg_scale" label="LM CFG" value={values.lm_cfg_scale} min={0.5} max={5} step={0.1}
        onChange={lm_cfg_scale => update({ lm_cfg_scale })} />
    </div>
    <Switch name="use_cot_caption" label="Let the language model rewrite the caption" checked={values.use_cot_caption}
      onChange={event => update({ use_cot_caption: event.currentTarget.checked })} />
    <button type="button" className="sek" name="ace_xl_sft_defaults" onClick={() => update({ ...defaults(), restoreModelDefaults: true })}>
      Model default
    </button>
    <span className="small">{DEFAULT_GUIDANCE_SCALE} / {DEFAULT_SHIFT} / {DEFAULT_LM_CFG_SCALE}</span>
  </div>;
}
