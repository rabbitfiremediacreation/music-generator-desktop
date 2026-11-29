import { Slider } from "./react/generation/Slider";
import {
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_LM_CFG_SCALE,
  DEFAULT_SHIFT,
  defaults,
  guidanceOversaturatesTurbo,
  type AceXlTurboEditorValues,
} from "./ace-xl-turbo";

/** Family-specific Advanced extras. Iterations and variance stay on the shared ACE controls. */
export function AceXlTurboFields({ values, update }: {
  values: AceXlTurboEditorValues;
  update: (patch: Partial<AceXlTurboEditorValues>) => void;
}) {
  const turboCfgWarning = guidanceOversaturatesTurbo(values.guidance_scale);
  return <div className="ace-xl-turbo-fields">
    <div className="field adv">
      <span className="lbl" title="Pinned ace-server auto-sets 1.0. Distilled turbo internalizes CFG; values above 1.0 still run and usually oversaturate.">Guidance</span>
      <Slider name="guidance_scale" label="Guidance" value={values.guidance_scale} min={0.5} max={5} step={0.1}
        risk={turboCfgWarning} onChange={guidance_scale => update({ guidance_scale })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Pinned ace-server auto-sets 3.0 when GGUF metadata reports turbo.">Shift</span>
      <Slider name="shift" label="Shift" value={values.shift} min={1} max={5} step={0.1}
        onChange={shift => update({ shift })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Language-model classifier-free guidance. Unused for cover/lego and when the language model is omitted.">LM CFG</span>
      <Slider name="lm_cfg_scale" label="LM CFG" value={values.lm_cfg_scale} min={0.5} max={5} step={0.1}
        onChange={lm_cfg_scale => update({ lm_cfg_scale })} />
    </div>
    <button type="button" className="sek" name="ace_xl_turbo_defaults" onClick={() => update({ ...defaults(), restoreModelDefaults: true })}>
      Model default
    </button>
    <span className="small">{DEFAULT_GUIDANCE_SCALE} / {DEFAULT_SHIFT} / {DEFAULT_LM_CFG_SCALE}</span>
  </div>;
}
