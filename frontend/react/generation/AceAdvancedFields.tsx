import { ACE_BASE_PROFILE } from "../../ace-base";
import type { AceOptions } from "../../ace-parameters";
import { Slider } from "./Slider";

export function AceAdvancedFields({
  ace,
  onChange,
}: {
  ace: AceOptions;
  onChange: (patch: AceOptions) => void;
}) {
  const shift = ace.shift ?? ACE_BASE_PROFILE.engineAutoShift;
  const guidance = ace.guidance_scale ?? ACE_BASE_PROFILE.engineAutoGuidance;
  const cfg = ace.lm_cfg_scale ?? 2;
  return <>
    <div className="field adv">
      <span className="lbl" title="DiT CFG. BASE uses 1.0 when this is omitted.">CFG</span>
      <Slider name="guidance_scale" label="CFG" value={guidance} min={0} max={20} step={0.1} onChange={guidance_scale => onChange({ ...ace, guidance_scale })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Flow-matching shift. BASE uses 1.0 when this is omitted.">Shift</span>
      <Slider name="shift" label="Shift" value={shift} min={0} max={10} step={0.1} onChange={next => onChange({ ...ace, shift: next })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Language-model CFG. ace-server uses 2.0 when this is omitted.">LM CFG</span>
      <Slider name="lm_cfg_scale" label="LM CFG" value={cfg} min={0} max={20} step={0.1} onChange={lm_cfg_scale => onChange({ ...ace, lm_cfg_scale })} />
    </div>
  </>;
}
