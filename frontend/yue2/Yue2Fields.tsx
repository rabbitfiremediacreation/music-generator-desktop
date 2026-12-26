import { Switch } from "../Switch";
import { InferenceGroup } from "../react/generation/InferenceGroup";
import { InferenceSlider } from "../react/generation/InferenceSlider";
import type { Yue2Options, Yue2Sampling } from "../types";
import { MAX_INFERENCE_STEPS } from "../generation-limits";
import { YUE2_APP_PEAK_CLIP, YUE2_DEFAULT_STEPS, YUE2_MAX_SCORE_BYTES, YUE2_SAMPLING_DEFAULTS, YUE2_SAMPLING_STAGES } from "./inventory";
import { yue2Text } from "./messages";
import "./fields.css";

export { reusedYue2Options } from "./inventory";

const samplingFields = {
  temperature: { min: 0, max: 5, step: 0.05, size: "S" },
  top_p: { min: 0.01, max: 1, step: 0.01, size: "S" },
  top_k: { min: 1, max: 1024, exactMax: 2_147_483_647, size: "L" },
  repetition_penalty: { min: 0.005, max: 3, step: 0.005, exactMax: Infinity, size: "L" },
  penalty_window: { min: 1, max: 100, size: "M" },
  min_tokens: { min: 0, max: 32768, size: "L" },
  max_tokens: { min: 1, max: 32768, size: "L" },
} as const;
const keys = Object.keys(samplingFields) as (keyof Yue2Sampling)[];

/** Validate constraints that number inputs alone cannot describe. */
export function yue2OptionsError(options: Yue2Options, instrumental: boolean): keyof ReturnType<typeof yue2Text> | undefined {
  const hasScore = Boolean(options.abc?.trim());
  if (options.cot === "off" && (instrumental || hasScore)) return "yue2_score_requires_planning";
  if (options.abc && (new TextEncoder().encode(options.abc).length > YUE2_MAX_SCORE_BYTES || options.abc.includes("\0"))) return "yue2_invalid_score";
  if (options.cfg_scale !== undefined && options.cfg_scale < 0 && options.cfg_scale !== -1) return "yue2_invalid_options";
  for (const stage of YUE2_SAMPLING_STAGES) {
    const defaults = YUE2_SAMPLING_DEFAULTS[stage];
    const sampling = options[stage];
    if (sampling && (sampling.top_p === 0 || sampling.repetition_penalty === 0 ||
      (sampling.min_tokens ?? defaults.min_tokens) > (sampling.max_tokens ?? defaults.max_tokens))) {
      return stage === "abc_sampling" ? "yue2_invalid_abc_sampling" : "yue2_invalid_semantic_sampling";
    }
  }
}

export function Yue2Fields({ options, onChange, language, embedded = false }: {
  options: Yue2Options; onChange: (options: Yue2Options) => void; language: string;
  embedded?: boolean;
}) {
  const t = yue2Text(language);
  const planning = <>
    <label className="field"><span className="lbl">{t.planning}</span>
      <select value={options.cot ?? "full"} onChange={event => onChange({ ...options, cot: event.currentTarget.value as Yue2Options["cot"] })}>
        <option value="full">{t.full}</option><option value="melody">{t.melody}</option><option value="off">{t.off}</option>
      </select>
    </label>
    <label className="field"><span className="lbl">{t.lm_seed}</span>
      <input name="lm_seed" type="number" min={-1} max={4_294_967_295} placeholder={t.linkedSeed}
        value={options.lm_seed ?? ""} onChange={event => onChange({
          ...options, lm_seed: event.currentTarget.value === "" ? undefined : event.currentTarget.valueAsNumber,
        })} />
    </label>
  </>;
  const synthesis = <>
    <InferenceSlider name="steps" label={t.steps} min={1} max={MAX_INFERENCE_STEPS} defaultValue={YUE2_DEFAULT_STEPS}
      value={options.steps} onChange={steps => onChange({ ...options, steps })} />
    <InferenceSlider name="peak_clip" label={t.peak_clip} min={0} max={999} defaultValue={YUE2_APP_PEAK_CLIP}
      value={options.peak_clip} onChange={peak_clip => onChange({ ...options, peak_clip })} />
    <InferenceSlider name="cfg_scale" label={t.cfg_scale} min={0} max={10} step={0.01} size="L"
      defaultValue={options.cot === "off" ? 1.01 : 1} value={options.cfg_scale === -1 ? undefined : options.cfg_scale}
      onChange={cfg_scale => onChange({ ...options, cfg_scale })} />
    <Switch name="yue2_auto_cfg" label={`${t.cfg_scale} · ${t.auto}`} checked={options.cfg_scale == null || options.cfg_scale === -1}
      onChange={event => onChange({ ...options, cfg_scale: event.currentTarget.checked ? undefined : options.cot === "off" ? 1.01 : 1 })} />
  </>;
  const score = <>
    <p className="small fine">{t.seedHelp}</p>
    <label className="field"><span className="lbl">{t.score}</span>
      <textarea rows={3} placeholder={t.auto} value={options.abc ?? ""} onChange={event => onChange({ ...options, abc: event.currentTarget.value || undefined, source_song_id: event.currentTarget.value ? options.source_song_id : undefined })} />
    </label>
  </>;
  const sampling = YUE2_SAMPLING_STAGES.map(stage => {
    const fields = <div className="inference-grid">{keys.map(key => <InferenceSlider key={key} name={`${stage}_${key}`} label={t[key]} language={language} {...samplingFields[key]}
        defaultValue={YUE2_SAMPLING_DEFAULTS[stage][key]} value={options[stage]?.[key]}
        onChange={value => onChange({ ...options, [stage]: { ...options[stage], [key]: value } })} />)}</div>;
    return embedded ? <InferenceGroup key={stage} title={t[stage]}>{fields}</InferenceGroup> :
      <details key={stage} className="yue2-sampling" onInvalid={event => { event.currentTarget.open = true; }}>
        <summary>{t[stage]}</summary>{fields}
      </details>;
  });
  const reset = <button className="sek secondary" type="button" onClick={() => onChange({})}>{t.reset}</button>;
  if (embedded) return <>
    <div className="inference-settings-groups">
      <InferenceGroup title={t.planning_group} open>
        <div className="inference-grid">{planning}</div>
        {score}
      </InferenceGroup>
      <InferenceGroup title={t.synthesis}><div className="inference-grid">{synthesis}</div></InferenceGroup>
      {sampling}
    </div>
    <div>{reset}</div>
  </>;
  return <details className="yue2-fields" onInvalid={event => { event.currentTarget.open = true; }}>
    <summary>{t.settings}</summary>
    <div className="inference-grid">{planning}{synthesis}</div>
    {score}
    {sampling}
    {reset}
  </details>;
}
