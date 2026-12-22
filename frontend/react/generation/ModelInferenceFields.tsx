import { Switch } from "../../Switch";
import { HeartMuLa3BFields } from "../../heartmula-3b-fields";
import { defaults as heartmulaDefaults } from "../../heartmula-3b";
import { MagentaFields } from "../../magenta/MagentaFields";
import { MagnetSmallFields } from "../../magnet-small-fields";
import { defaults as magnetDefaults } from "../../magnet-small";
import { MINIMAX_DEFAULT_MEM_SAVER, MINIMAX_DEFAULT_WAV_FORMAT, minimaxParameter, type MiniMaxWavFormat } from "../../minimax-music3";
import { MulacoverFields } from "../../mulacover-fields";
import { defaults as coverDefaults } from "../../mulacover-options";
import { Text2midiFields } from "../../text2midi-fields";
import type { ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { InferenceSlider } from "./InferenceSlider";
import { NegativePromptField } from "./NegativePromptField";
import type { TextBudget } from "./text-budget";
import { inferenceOptionKey, negativePromptActive, type ModelInferenceDraft } from "./model-inference";

function ChoiceField<T extends string>({ name, label, value, items, onChange }: {
  name: string; label: string; value: T; items: readonly T[]; onChange: (value: T) => void;
}) {
  return <label className="field"><span className="lbl">{label}</span>
    <select name={name} value={value} onChange={event => {
      const next = items.find(item => item === event.currentTarget.value);
      if (next) onChange(next);
    }}>{items.map(item => <option key={item}>{item}</option>)}</select>
  </label>;
}

export function ModelInferenceFields({ selection, draft, negativeBudget, update }: {
  selection: ModelSelection | null | undefined; draft: ModelInferenceDraft; negativeBudget?: TextBudget | null;
  update: (patch: ModelInferenceDraft) => void;
}) {
  const { language } = useI18n();
  const de = language === "de";
  const key = inferenceOptionKey(selection);
  if (key === "heartmula") return <HeartMuLa3BFields embedded language={language} values={{ ...heartmulaDefaults(), ...draft.heartmula, restoreModelDefaults: false }}
    update={({ restoreModelDefaults: reset, ...patch }) => update({ heartmula: reset ? undefined : { ...draft.heartmula, ...patch } })} />;
  if (key === "mulacover") return <MulacoverFields embedded values={{ ...coverDefaults(), ...draft.mulacover, restoreModelDefaults: false }}
    update={({ restoreModelDefaults: reset, reference_mode: _mode, ...patch }) => update({ mulacover: reset ? undefined : { ...draft.mulacover, ...patch } })} />;
  if (key === "magenta") return <MagentaFields embedded options={draft.magenta ?? {}} language={language} onChange={magenta => update({ magenta })} />;
  if (key === "magnet") return <MagnetSmallFields embedded values={{ ...magnetDefaults(), ...draft.magnet }} language={language}
    onChange={magnet => update({ magnet })} />;
  if (key === "text2midi") return <Text2midiFields embedded options={draft.text2midi ?? {}} onChange={text2midi => update({ text2midi })} />;
  if (key === "mimetic" && negativePromptActive(selection, draft)) {
    return <NegativePromptField value={draft.mimetic?.negative_prompt} budget={negativeBudget} onChange={negative_prompt => update({ mimetic: { negative_prompt } })} />;
  }
  if (key === "stable_audio") {
    const options = draft.stable_audio ?? {};
    return <>
      <ChoiceField name="sampler_mode" label="Sampler" value={options.sampler_mode ?? "pingpong"}
        items={["pingpong", "euler"] as const} onChange={sampler_mode => update({ stable_audio: { ...options, sampler_mode } })} />
      {!selection?.synthesis.startsWith("stable-audio-3-small-sfx") && <InferenceSlider name="apg_scale" label="APG" min={0} max={20}
        value={options.apg_scale} defaultValue={1} step={0.1} onChange={apg_scale => update({ stable_audio: { ...options, apg_scale } })} />}
      {negativePromptActive(selection, draft) && <NegativePromptField value={options.negative_prompt}
        onChange={negative_prompt => update({ stable_audio: { ...options, negative_prompt } })} />}
    </>;
  }
  if (key === "minimax") {
    const options = draft.minimax ?? {};
    const fields = {
      num_inference_steps: de ? "Flow-Schritte" : "Flow steps", guidance_scale: "Flow CFG",
      ar_guidance_scale: "AR CFG", top_k: "Top-k", flow_uncond_interval: de ? "Flow-Intervall" : "Flow interval",
      flow_uncond_warmup: de ? "Flow-Aufwärmschritte" : "Flow warm-up steps",
      flow_chunk_hop_frames: de ? "Flow-Schrittweite (Frames)" : "Flow hop (frames)",
    };
    return <div className="inference-grid">{(Object.keys(fields) as (keyof typeof fields)[]).map(name => {
      const field = minimaxParameter(name);
      if (!field) return null;
      return <InferenceSlider key={name} name={name} label={fields[name]} min={field.min === Number.MIN_VALUE ? 0.01 : field.min ?? 0}
        max={field.max ?? 200} step={field.kind === "integer" ? 1 : 0.01}
        size={name === "flow_chunk_hop_frames" ? "L" : "M"} value={options[name]} defaultValue={Number(field.default)}
        onChange={value => update({ minimax: { ...options, [name]: value } })} />;
    })}
      <label className="field"><span className="lbl">{de ? "Audioformat" : "Audio format"}</span>
        <select name="output_format" value={options.output_format ?? MINIMAX_DEFAULT_WAV_FORMAT}
          onChange={event => update({ minimax: { ...options, output_format: event.currentTarget.value as MiniMaxWavFormat } })}>
          <option value="wav16">WAV · PCM 16 Bit</option>
          <option value="wav24">WAV · PCM 24 Bit</option>
          <option value="wav32">WAV · Float 32 Bit</option>
        </select>
      </label>
      <Switch name="mem_saver" label={de ? "Speicher sparen" : "Save memory"} checked={options.mem_saver ?? MINIMAX_DEFAULT_MEM_SAVER}
        title={de ? "Lädt große Modellstufen erst, wenn sie gebraucht werden." : "Loads large model stages only when needed."}
        onChange={event => update({ minimax: { ...options, mem_saver: event.currentTarget.checked } })} />
    </div>;
  }
  if (key === "musicgen") {
    const options = draft.musicgen ?? {};
    return <>
      <Switch name="use_sampling" label="Sampling" checked={options.use_sampling ?? true}
        onChange={event => update({ musicgen: { ...options, use_sampling: event.currentTarget.checked } })} />
      {(options.use_sampling ?? true) && <div className="inference-grid">
        <InferenceSlider name="temperature" label={de ? "Temperatur" : "Temperature"} min={0} max={5} value={options.temperature} defaultValue={1} step={0.05} size="S"
          onChange={temperature => update({ musicgen: { ...options, temperature } })} />
        <InferenceSlider name="top_k" label="Top-k" min={0} max={10000} step={1} value={options.top_k} defaultValue={250} size="L"
          onChange={top_k => update({ musicgen: { ...options, top_k } })} />
        <InferenceSlider name="top_p" label="Top-p" min={0} max={1} value={options.top_p} defaultValue={0} step={0.01} size="S"
          onChange={top_p => update({ musicgen: { ...options, top_p } })} />
      </div>}
      <Switch name="two_step_cfg" label={de ? "Zweistufiges CFG" : "Two-step CFG"} checked={options.two_step_cfg ?? false}
        onChange={event => update({ musicgen: { ...options, two_step_cfg: event.currentTarget.checked } })} />
    </>;
  }
  return null;
}
