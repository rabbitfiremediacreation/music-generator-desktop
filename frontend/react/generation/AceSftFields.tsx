import { Switch } from "../../Switch";
import { ACE_SFT_SOLVERS, aceSftDefaults, aceSftError, aceSftText, type AceSftControls } from "../../ace-sft";

function NumberField({ label, value, min, max, step, onChange }: {
  label: string; value: number; min: number; max: number; step?: number; onChange: (value: number) => void;
}) {
  return <label className="field"><span className="lbl">{label}</span>
    <input name={label} type="number" min={min} max={max} step={step ?? 1} value={value}
      aria-label={label} onChange={event => onChange(event.currentTarget.valueAsNumber)} />
  </label>;
}

export function AceSftFields({ values, onChange, language, backend = "gpu" }: {
  values: AceSftControls; onChange: (values: AceSftControls) => void; language: string; backend?: string;
}) {
  const t = aceSftText(language);
  const error = aceSftError(values);
  return <div className="ace-sft-fields">
    <div className="grid">
      <NumberField label={t.guidance} value={values.guidance_scale} min={0} max={10} step={0.1}
        onChange={guidance_scale => onChange({ ...values, guidance_scale })} />
      <NumberField label={t.shift} value={values.shift} min={0} max={10} step={0.1}
        onChange={shift => onChange({ ...values, shift })} />
      <NumberField label={t.lm_cfg} value={values.lm_cfg_scale} min={0} max={10} step={0.1}
        onChange={lm_cfg_scale => onChange({ ...values, lm_cfg_scale })} />
      <NumberField label={t.lm_top_p} value={values.lm_top_p} min={0.05} max={1} step={0.05}
        onChange={lm_top_p => onChange({ ...values, lm_top_p })} />
      <NumberField label={t.lm_top_k} value={values.lm_top_k} min={0} max={10_000}
        onChange={lm_top_k => onChange({ ...values, lm_top_k })} />
      <label className="field"><span className="lbl">{t.solver}</span>
        <select name="solver" aria-label={t.solver} value={values.solver}
          onChange={event => onChange({ ...values, solver: event.currentTarget.value as AceSftControls["solver"] })}>
          {ACE_SFT_SOLVERS.map(solver => <option key={solver} value={solver}>{solver}</option>)}
        </select>
      </label>
      {values.solver === "stork4" && <NumberField label={t.stork} value={values.stork_substeps} min={1} max={64}
        onChange={stork_substeps => onChange({ ...values, stork_substeps })} />}
    </div>
    <Switch name="use_cot_caption" label={t.cot} checked={values.use_cot_caption}
      onChange={event => onChange({ ...values, use_cot_caption: event.currentTarget.checked })} />
    {error && <p className="small warn" role="alert">{t[error as keyof typeof t] ?? error}</p>}
    <button className="sek secondary" type="button" onClick={() => onChange(aceSftDefaults(backend))}>{t.reset}</button>
  </div>;
}
