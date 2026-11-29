import { Switch } from "../Switch";
import type { AceTurboDcwMode, AceTurboOptions, AceTurboSolver } from "../ace-turbo";
import {
  ACE_TURBO_DCW_MODES, ACE_TURBO_DEFAULT_GUIDANCE, ACE_TURBO_DEFAULT_LM_CFG,
  ACE_TURBO_DEFAULT_LM_TOP_K, ACE_TURBO_DEFAULT_LM_TOP_P, ACE_TURBO_DEFAULT_SHIFT,
  ACE_TURBO_SOLVERS, aceTurboOptionsError,
} from "../ace-turbo";
import { aceTurboText } from "./messages";
import "./fields.css";

function NumericField({ label, placeholder, value, onChange, ...bounds }: {
  label: string; placeholder: string; value?: number; onChange: (value?: number) => void;
  min?: number; max?: number; step?: string;
}) {
  return <label className="field">
    <span className="lbl">{label}</span>
    <input type="number" {...bounds} placeholder={placeholder} value={value ?? ""}
      onChange={event => onChange(event.currentTarget.value === "" ? undefined : event.currentTarget.valueAsNumber)} />
  </label>;
}

export function AceTurboFields({ options, onChange, language, hasLm }: {
  options: AceTurboOptions; onChange: (options: AceTurboOptions) => void; language: string; hasLm: boolean;
}) {
  const t = aceTurboText(language);
  const problem = aceTurboOptionsError(options, hasLm);
  return <details className="ace-turbo-fields" onInvalid={event => { event.currentTarget.open = true; }}>
    <summary>{t.settings}</summary>
    <div className="ace-turbo-field-grid">
      <NumericField label={t.guidance} min={0} max={20} step="any" placeholder={String(ACE_TURBO_DEFAULT_GUIDANCE)}
        value={options.guidance_scale} onChange={guidance_scale => onChange({ ...options, guidance_scale })} />
      <NumericField label={t.shift} min={0} max={10} step="any" placeholder={String(ACE_TURBO_DEFAULT_SHIFT)}
        value={options.shift} onChange={shift => onChange({ ...options, shift })} />
      {hasLm && <>
        <NumericField label={t.lm_cfg} min={0} max={10} step="any" placeholder={String(ACE_TURBO_DEFAULT_LM_CFG)}
          value={options.lm_cfg_scale} onChange={lm_cfg_scale => onChange({ ...options, lm_cfg_scale })} />
        <NumericField label={t.lm_top_p} min={0.01} max={1} step="any" placeholder={String(ACE_TURBO_DEFAULT_LM_TOP_P)}
          value={options.lm_top_p} onChange={lm_top_p => onChange({ ...options, lm_top_p })} />
        <NumericField label={t.lm_top_k} min={0} placeholder={String(ACE_TURBO_DEFAULT_LM_TOP_K)}
          value={options.lm_top_k} onChange={lm_top_k => onChange({ ...options, lm_top_k })} />
      </>}
    </div>
    <p className="small fine">{t.guidanceHelp}</p>
    <p className="small fine">{t.shiftHelp}</p>
    {hasLm && <Switch name="use_cot_caption" label={t.use_cot} checked={options.use_cot_caption === true}
      onChange={event => onChange({ ...options, use_cot_caption: event.currentTarget.checked || undefined })} />}
    {hasLm && <p className="small fine">{t.cotHelp}</p>}
    {hasLm && <label className="field"><span className="lbl">{t.lm_negative}</span>
      <textarea rows={2} value={options.lm_negative_prompt ?? ""}
        onChange={event => onChange({ ...options, lm_negative_prompt: event.currentTarget.value || undefined })} />
    </label>}
    <details className="ace-turbo-advanced">
      <summary>{t.solver}</summary>
      <div className="ace-turbo-field-grid">
        <label className="field"><span className="lbl">{t.solver}</span>
          <select value={options.solver ?? "euler"} onChange={event => {
            const solver = event.currentTarget.value as AceTurboSolver;
            onChange({ ...options, solver, stork_substeps: solver === "stork4" ? options.stork_substeps : undefined });
          }}>
            {ACE_TURBO_SOLVERS.map(solver => <option key={solver} value={solver}>{solver}</option>)}
          </select>
        </label>
        {options.solver === "stork4" && <NumericField label={t.stork_substeps} min={1} max={64} placeholder="10"
          value={options.stork_substeps} onChange={stork_substeps => onChange({ ...options, stork_substeps })} />}
        <label className="field"><span className="lbl">{t.dcw_mode}</span>
          <select value={options.dcw_mode ?? "low"} onChange={event => {
            const dcw_mode = event.currentTarget.value as AceTurboDcwMode;
            onChange({ ...options, dcw_mode, dcw_high_scaler: dcw_mode === "double" ? options.dcw_high_scaler : undefined });
          }}>
            {ACE_TURBO_DCW_MODES.map(mode => <option key={mode} value={mode}>{mode}</option>)}
          </select>
        </label>
        <NumericField label={t.dcw_scaler} min={0} max={2} step="any" placeholder="0"
          value={options.dcw_scaler} onChange={dcw_scaler => onChange({ ...options, dcw_scaler })} />
        {options.dcw_mode === "double" && <NumericField label={t.dcw_high_scaler} min={0} max={2} step="any" placeholder="0"
          value={options.dcw_high_scaler} onChange={dcw_high_scaler => onChange({ ...options, dcw_high_scaler })} />}
      </div>
      <label className="field"><span className="lbl">{t.custom_timesteps}</span>
        <input value={options.custom_timesteps ?? ""} placeholder={t.auto}
          onChange={event => onChange({ ...options, custom_timesteps: event.currentTarget.value || undefined })} />
      </label>
    </details>
    {problem && <p className="setup-error" role="status">{t[problem]}</p>}
    <button className="sek secondary" type="button" onClick={() => onChange({})}>{t.reset}</button>
  </details>;
}
