import {
  DEFAULT_CODEC_GUIDANCE_SCALE,
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_NUM_INFERENCE_STEPS,
  DEFAULT_TEMPERATURE,
  DEFAULT_TOP_K,
  defaults,
  type MulacoverEditorValues,
} from "./mulacover-options";
import { InferenceSlider } from "./react/generation/InferenceSlider";
import { MAX_INFERENCE_STEPS } from "./generation-limits";
import "./mulacover-fields.css";

/** Sampling extras for MuLaCover Q8_0 / F16. Reference, lyrics, style, duration and seed stay on the shared form. */
export function MulacoverFields({ values, update, embedded = false }: {
  values: MulacoverEditorValues;
  embedded?: boolean;
  update: (patch: Partial<MulacoverEditorValues>) => void;
}) {
  const fields = <>
    <div className="inference-grid">
      <InferenceSlider name="temperature" label="Temperature" min={0.01} max={5} step={0.01} defaultValue={DEFAULT_TEMPERATURE} exactMax={Infinity} value={values.temperature}
        onChange={temperature => update({ temperature })} />
      <InferenceSlider name="top_k" label="Top-k" min={1} max={1000} exactMax={4_294_967_295} defaultValue={DEFAULT_TOP_K} size="L" value={values.top_k}
        onChange={top_k => update({ top_k })} />
      <InferenceSlider name="guidance_scale" label="Guidance" min={0.01} max={20} step={0.01} exactMax={Infinity} defaultValue={DEFAULT_GUIDANCE_SCALE} value={values.guidance_scale}
        onChange={guidance_scale => update({ guidance_scale })} />
    </div>

      <div className="inference-grid">
        <InferenceSlider name="num_inference_steps" label="Codec steps" min={1} max={MAX_INFERENCE_STEPS} defaultValue={DEFAULT_NUM_INFERENCE_STEPS} value={values.num_inference_steps}
          onChange={num_inference_steps => update({ num_inference_steps })} />
        <InferenceSlider name="codec_guidance_scale" label="Codec guidance" min={0.01} max={20} step={0.01} exactMax={Infinity} defaultValue={DEFAULT_CODEC_GUIDANCE_SCALE} value={values.codec_guidance_scale}
          onChange={codec_guidance_scale => update({ codec_guidance_scale })} />
        <InferenceSlider name="reference_bpm" label="Reference BPM" min={0} max={300} step={1} exactMax={Infinity} defaultValue={0} value={values.bpm ?? 0}
          onChange={bpm => update({ bpm: bpm > 0 ? bpm : undefined })} />
      </div>
  </>;
  return embedded ? fields : <details className="mulacover-fields">
    <summary>MuLaCover settings</summary>{fields}
    <button type="button" className="sek" name="mulacover_defaults" onClick={() => update({ ...defaults(), restoreModelDefaults: true })}>
      Model default
    </button>
    <span className="small">{DEFAULT_TEMPERATURE} / {DEFAULT_TOP_K} / {DEFAULT_GUIDANCE_SCALE} · codec {DEFAULT_NUM_INFERENCE_STEPS} / {DEFAULT_CODEC_GUIDANCE_SCALE}</span>
  </details>;
}
