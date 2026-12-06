import { Switch } from "./Switch";
import {
  DEFAULT_CODEC_DURATION_SEC,
  DEFAULT_INFINITE_CHUNK_AUDIO_DURATION_MS,
  DEFAULT_CODEC_GUIDANCE_SCALE,
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_NUM_INFERENCE_STEPS,
  DEFAULT_TEMPERATURE,
  DEFAULT_TEXT_CHUNK_SIZE,
  DEFAULT_TOP_K,
  defaults,
  type HeartMuLa3BEditorValues,
} from "./heartmula-3b";
import { InferenceSlider } from "./react/generation/InferenceSlider";
import { MAX_INFERENCE_STEPS } from "./generation-limits";
import "./heartmula-3b-fields.css";

/** Controls shared by the HeartMuLa 3B and Happy New Year profiles. */
export function HeartMuLa3BFields({ values, update, embedded = false, language = "en" }: {
  values: HeartMuLa3BEditorValues;
  embedded?: boolean;
  language?: string;
  update: (patch: Partial<HeartMuLa3BEditorValues>) => void;
}) {
  const de = language === "de";
  const fields = <>
    <div className="inference-grid">
      <InferenceSlider name="temperature" label={de ? "Temperatur" : "Temperature"} min={0.01} max={5} step={0.01}
        defaultValue={DEFAULT_TEMPERATURE} exactMax={Infinity} size="S" value={values.temperature}
        onChange={temperature => update({ temperature })} />
      <InferenceSlider name="top_k" label="Top-k" min={1} max={1000} exactMax={4_294_967_295}
        defaultValue={DEFAULT_TOP_K} value={values.top_k} onChange={top_k => update({ top_k })} />
      <InferenceSlider name="guidance_scale" label="MuLa CFG" min={0.01} max={20} step={0.01}
        exactMax={Infinity} defaultValue={DEFAULT_GUIDANCE_SCALE} size="S" value={values.guidance_scale}
        onChange={guidance_scale => update({ guidance_scale })} />
      <InferenceSlider name="num_inference_steps" label={de ? "Codec-Schritte" : "Codec steps"}
        min={1} max={MAX_INFERENCE_STEPS} defaultValue={DEFAULT_NUM_INFERENCE_STEPS}
        size="S" value={values.num_inference_steps} onChange={num_inference_steps => update({ num_inference_steps })} />
      <InferenceSlider name="codec_guidance_scale" label="Codec CFG" min={0.01} max={20} step={0.01}
        exactMax={Infinity} defaultValue={DEFAULT_CODEC_GUIDANCE_SCALE} size="S" value={values.codec_guidance_scale}
        onChange={codec_guidance_scale => update({ codec_guidance_scale })} />
      <InferenceSlider name="codec_duration_sec" label={de ? "Codec-Blockdauer (s)" : "Codec block duration (s)"}
        min={0.01} max={120} step={0.01} exactMax={Infinity} defaultValue={DEFAULT_CODEC_DURATION_SEC}
        value={values.codec_duration_sec} onChange={codec_duration_sec => update({ codec_duration_sec })} />
    </div>
    <div className="inference-settings-fields">
      <Switch name="infinite_mode" label={de ? "Text in Abschnitte teilen" : "Split lyrics into sections"}
        checked={values.infinite_mode} onChange={event => update({ infinite_mode: event.currentTarget.checked })} />
      {values.infinite_mode && <>
        <p className="small">{de
          ? "HeartMuLa erzeugt die Abschnitte separat. Die eingestellte Gesamtdauer bleibt das Budget für alle Abschnitte zusammen."
          : "HeartMuLa generates each section separately and uses the overall duration as the budget for all sections."}</p>
        <div className="inference-grid">
          <InferenceSlider name="text_chunk_size" label={de ? "Zeichen pro Textabschnitt" : "Characters per text section"}
            min={1} max={8192} exactMax={4_294_967_295} defaultValue={DEFAULT_TEXT_CHUNK_SIZE}
            value={values.text_chunk_size} onChange={text_chunk_size => update({ text_chunk_size })} />
          <InferenceSlider name="infinite_chunk_audio_duration_ms" label={de ? "Audio-Limit je Abschnitt (s)" : "Audio limit per section (s)"}
            min={1} max={240} step={0.1} exactMin={0.001} exactMax={4_294_967.295}
            defaultValue={DEFAULT_INFINITE_CHUNK_AUDIO_DURATION_MS / 1000}
            value={values.infinite_chunk_audio_duration_ms / 1000}
            onChange={seconds => update({ infinite_chunk_audio_duration_ms: Math.round(seconds * 1000) })} />
        </div>
      </>}
      <Switch name="mem_saver" label={de ? "Speicher sparen" : "Save memory"} checked={values.mem_saver}
        aria-describedby="heartmula-memory-hint" onChange={event => update({ mem_saver: event.currentTarget.checked })} />
      <p className="small" id="heartmula-memory-hint">{de
        ? "Gibt zwischengespeicherte Berechnungsdaten zwischen Generierungsphasen frei."
        : "Releases cached computation data between generation stages."}</p>
    </div>
  </>;
  return embedded ? fields : <details className="heartmula-3b-fields">
    <summary>{de ? "HeartMuLa-Einstellungen" : "HeartMuLa settings"}</summary>{fields}
    <button type="button" className="sek" name="heartmula_3b_defaults" onClick={() => update({ ...defaults(), restoreModelDefaults: true })}>
      {de ? "Modellvorgaben" : "Model default"}
    </button>
  </details>;
}
