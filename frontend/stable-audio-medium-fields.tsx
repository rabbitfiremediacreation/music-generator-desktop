import { MAX_INFERENCE_STEPS } from "./generation-limits";
import { Slider } from "./react/generation/Slider";
import {
  AUDIO_INPUT_KINDS,
  DEFAULT_APG_SCALE,
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_INFERENCE_STEPS,
  DEFAULT_SAMPLER_MODE,
  MAX_DURATION,
  MIN_DURATION,
  SAMPLER_MODES,
  defaults,
  type StableAudioMediumEditorValues,
} from "./stable-audio-medium";

/** Medium-specific Advanced extras. Duration and seed stay on the shared editor. */
export function StableAudioMediumFields({ values, update }: {
  values: StableAudioMediumEditorValues;
  update: (patch: Partial<StableAudioMediumEditorValues>) => void;
}) {
  return <div className="stable-audio-medium-fields">
    <div className="field adv">
      <span className="lbl" title="Pinned audio.cpp default is 8 diffusion steps for every Medium precision.">Steps</span>
      <Slider name="inference_steps" label="Steps" value={values.inference_steps} min={1} max={MAX_INFERENCE_STEPS}
        onChange={inference_steps => update({ inference_steps })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Classifier-free guidance. Pinned audio.cpp default is 1.">Guidance</span>
      <Slider name="guidance_scale" label="Guidance" value={values.guidance_scale} min={0} max={8} step={0.1}
        onChange={guidance_scale => update({ guidance_scale })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Adaptive projected guidance. Pinned audio.cpp default is 1.">APG</span>
      <Slider name="apg_scale" label="APG" value={values.apg_scale} min={0} max={8} step={0.1}
        onChange={apg_scale => update({ apg_scale })} />
    </div>
    <label className="field">
      <span className="lbl">Sampler</span>
      <select name="sampler_mode" value={values.sampler_mode} onChange={event => update({ sampler_mode: event.target.value as StableAudioMediumEditorValues["sampler_mode"] })}>
        {SAMPLER_MODES.map(mode => <option key={mode} value={mode}>{mode}</option>)}
      </select>
    </label>
    <label className="field">
      <span className="lbl" title="Audio-to-audio is in the pinned spec. Desktop Medium profiles do not enable reference audio yet.">Audio input</span>
      <select name="audio_input_kind" value={values.audio_input_kind} onChange={event => update({ audio_input_kind: event.target.value as StableAudioMediumEditorValues["audio_input_kind"] })}>
        <option value="">Off (text-to-music)</option>
        {AUDIO_INPUT_KINDS.map(kind => <option key={kind} value={kind}>{kind}</option>)}
      </select>
    </label>
    {values.audio_input_kind !== "" && <div className="field adv">
      <span className="lbl" title="1 keeps the input as conditioning only. Lower values mix more of the source.">Init noise</span>
      <Slider name="init_noise_level" label="Init noise" value={values.init_noise_level} min={0} max={1} step={0.05}
        onChange={init_noise_level => update({ init_noise_level })} />
    </div>}
    {values.audio_input_kind === "inpaint_audio" && <div className="grid">
      <label className="field"><span className="lbl">Inpaint start (s)</span>
        <input name="inpaint_mask_start_sec" value={values.inpaint_mask_start_sec} onChange={event => update({ inpaint_mask_start_sec: event.target.value })} />
      </label>
      <label className="field"><span className="lbl">Inpaint end (s)</span>
        <input name="inpaint_mask_end_sec" value={values.inpaint_mask_end_sec} onChange={event => update({ inpaint_mask_end_sec: event.target.value })} />
      </label>
    </div>}
    <button type="button" className="sek" name="stable_audio_medium_defaults" onClick={() => update({ ...defaults(), restoreModelDefaults: true })}>
      Model default
    </button>
    <span className="small">{MIN_DURATION}–{MAX_DURATION}s · {DEFAULT_INFERENCE_STEPS} steps · CFG {DEFAULT_GUIDANCE_SCALE} · APG {DEFAULT_APG_SCALE} · {DEFAULT_SAMPLER_MODE}</span>
  </div>;
}
