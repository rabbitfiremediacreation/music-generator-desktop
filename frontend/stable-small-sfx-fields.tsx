import { Slider } from "./react/generation/Slider";
import {
  DEFAULT_DURATION,
  DEFAULT_GUIDANCE,
  DEFAULT_SAMPLER_MODE,
  DEFAULT_STEPS,
  MAX_DURATION,
  MAX_GUIDANCE,
  MIN_DURATION,
  MIN_GUIDANCE,
  SAMPLER_MODES,
  defaults,
  type SamplerMode,
  type StableSmallSfxEditorValues,
} from "./stable-small-sfx";
import { MAX_INFERENCE_STEPS } from "./generation-limits";

/** SFX-only extras. Duration and seed stay on the shared non-advanced Studio controls. */
export function StableSmallSfxFields({ values, update }: {
  values: StableSmallSfxEditorValues;
  update: (patch: Partial<StableSmallSfxEditorValues>) => void;
}) {
  return <div className="stable-small-sfx-fields">
    <div className="field adv">
      <span className="lbl" title="Pinned audio.cpp default is 8 diffusion steps for Stable Audio 3.">Steps</span>
      <Slider name="inference_steps" label="Steps" value={values.inference_steps} min={1} max={MAX_INFERENCE_STEPS}
        onChange={inference_steps => update({ inference_steps })} />
    </div>
    <div className="field adv">
      <span className="lbl" title="Classifier-free guidance. Pinned audio.cpp default is 1.">Guidance</span>
      <Slider name="cfg_scale" label="Guidance" value={values.guidance_scale} min={MIN_GUIDANCE} max={MAX_GUIDANCE} step={0.1}
        onChange={guidance_scale => update({ guidance_scale })} />
    </div>
    <label className="field">
      <span className="lbl" title="Stable Audio 3 diffusion sampler. pingpong is the SFX studio default.">Sampler</span>
      <select name="sampler_mode" aria-label="Sampler" value={values.sampler_mode}
        onChange={event => update({ sampler_mode: event.currentTarget.value as SamplerMode })}>
        {SAMPLER_MODES.map(mode => <option key={mode} value={mode}>{mode}</option>)}
      </select>
    </label>
    <button type="button" className="sek" name="stable_small_sfx_defaults" onClick={() => update({
      ...defaults(), duration: DEFAULT_DURATION, restoreModelDefaults: true,
    })}>
      Model default
    </button>
    <span className="small">{DEFAULT_DURATION}s / {DEFAULT_STEPS} / {DEFAULT_GUIDANCE} / {DEFAULT_SAMPLER_MODE} · {MIN_DURATION}–{MAX_DURATION}s</span>
  </div>;
}
