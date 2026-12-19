import { validate as heartmulaError } from "../../heartmula-3b";
import { magentaOptionsError } from "../../magenta/MagentaFields";
import { magentaErrorText } from "../../magenta/messages";
import { magnetErrorText, validate as magnetError } from "../../magnet-small";
import { minimaxOptionsError } from "../../minimax-music3";
import { validate as mulacoverError } from "../../mulacover-options";
import { text2midiOptionsError } from "../../text2midi";
import type { Generation, ModelInferenceOptions, ModelSelection, RemixMode } from "../../types";

type InferenceRequest = ModelInferenceOptions & Pick<Generation, "lora" | "yue2_nar_lora">;
export type ModelInferenceDraft = InferenceRequest & Pick<Generation, "inference_steps" | "cfg_scale" | "keep_caption">;

const providerOptions: Partial<Record<string, keyof ModelInferenceOptions>> = {
  "ace-step": "ace", heartmula: "heartmula", "stable-audio-3": "stable_audio", "mimetic-a0": "mimetic", "minimax-music3": "minimax",
  "magenta-realtime-2": "magenta", mulacover: "mulacover", text2midi: "text2midi",
};

export function inferenceOptionKey(selection: ModelSelection | null | undefined): keyof ModelInferenceOptions | undefined {
  if (!selection) return undefined;
  if (selection.provider === "audiocraft") return selection.synthesis === "magnet-small-30secs" ? "magnet" : "musicgen";
  return providerOptions[selection.provider];
}

export function isContinuousAce(selection: ModelSelection | null | undefined): boolean {
  return selection?.synthesis.startsWith("acestep-v15-turbo-continuous-") ?? false;
}

export function isBaseAce(selection?: ModelSelection): boolean {
  return selection?.provider === "ace-step" && /^acestep-v15-(xl-)?base-/.test(selection.synthesis);
}

export function defaultAceTrack(mode: "extract" | "complete"): string {
  return mode === "extract" ? "vocals" : "drums";
}

export function aceUsesPlanning(selection: ModelSelection | null | undefined, draft: ModelInferenceDraft, mode?: RemixMode): boolean {
  return Boolean(selection?.language && !mode && !draft.ace?.skip_lm && !draft.ace?.audio_codes?.trim());
}

export function negativePromptActive(selection: ModelSelection | null | undefined, draft: ModelInferenceDraft, mode?: RemixMode): boolean {
  switch (inferenceOptionKey(selection)) {
    case "ace": return aceUsesPlanning(selection, draft, mode) && Math.fround(draft.ace?.lm_cfg_scale ?? 2) > 1;
    case "stable_audio": return Math.fround(draft.cfg_scale ?? 1) !== 1;
    case "mimetic": return (draft.cfg_scale ?? 6) > 1;
    default: return false;
  }
}

export function aceShiftDefault(selection: ModelSelection | null | undefined, legacy = false): number {
  const synthesis = selection?.synthesis ?? "";
  if (!legacy && synthesis.startsWith("acestep-v15-xl-base-")) return 3;
  if (!legacy && synthesis.startsWith("acestep-v15-turbo-shift1-")) return 1;
  return synthesis.includes("turbo") ? 3 : 1;
}

export function restoreModelInference(params: Generation, selection: ModelSelection | null | undefined): ModelInferenceDraft {
  const common = { inference_steps: params.inference_steps, cfg_scale: params.cfg_scale };
  if (selection?.provider === "yue2") return { ...common, lora: params.lora, yue2_nar_lora: params.yue2_nar_lora };
  if (selection?.provider === "diffrhythm2" || selection?.provider === "ace-music-flash") return { ...common, lora: params.lora };
  const key = inferenceOptionKey(selection);
  if (key === "ace") {
    const { guidance_scale, ...ace } = params.ace ?? {};
    if (!isContinuousAce(selection) && !ace.custom_timesteps) ace.shift ??= aceShiftDefault(selection, true);
    return { ...common, cfg_scale: guidance_scale ?? params.cfg_scale ?? 1, keep_caption: params.keep_caption ?? true, ace, lora: params.lora };
  }
  if (key === "musicgen") {
    const { cfg_coef, ...musicgen } = params.musicgen ?? {};
    return { ...common, cfg_scale: cfg_coef ?? params.cfg_scale, musicgen, ...(params.lora ? { lora: params.lora } : {}) };
  }
  if (key === "stable_audio" || key === "heartmula" || key === "minimax") {
    return { ...common, [key]: params[key], ...(params.lora ? { lora: params.lora } : {}) };
  }
  return key ? { ...common, [key]: params[key] } : common;
}

export function modelInferenceOptions(selection: ModelSelection | null | undefined, draft: ModelInferenceDraft, mode?: RemixMode): InferenceRequest {
  if (selection?.provider === "yue2" && draft.lora) return { lora: draft.lora, yue2_nar_lora: draft.yue2_nar_lora };
  if ((selection?.provider === "diffrhythm2" || selection?.provider === "ace-music-flash") && draft.lora) return { lora: draft.lora };
  const key = inferenceOptionKey(selection);
  switch (key) {
    case "ace": {
      const { shift, guidance_scale: _scale, stork_substeps, audio_cover_strength, cover_noise_strength,
        repainting_start, repainting_end, track, lm_seed, lm_negative_prompt, audio_codes, skip_lm, peak_clip, mp3_bitrate, ...ace } = draft.ace ?? {};
      const codes = audio_codes?.trim();
      const usesLM = aceUsesPlanning(selection, draft, mode);
      return { ...(draft.lora ? { lora: draft.lora } : {}), ace: {
        ...ace,
        ...(mode === "extend" ? { output_format: "wav16" } : {}),
        ...(!isContinuousAce(selection) && !ace.custom_timesteps ? { shift: shift ?? aceShiftDefault(selection) } : {}),
        ...(ace.solver === "stork4" ? { stork_substeps: stork_substeps ?? 10 } : {}),
        ...(ace.output_format === undefined || ace.output_format === "wav16" || ace.output_format === "wav24" ? { peak_clip } : {}),
        ...(ace.output_format === "mp3" ? { mp3_bitrate } : {}),
        ...(mode === "cover" || mode === "cover-nofsq" ? { audio_cover_strength, cover_noise_strength } : {}),
        ...(mode === "repaint" ? { repainting_start, repainting_end } : {}),
        ...(mode === "extract" || mode === "complete" ? { track: track ?? defaultAceTrack(mode) } : {}),
        ...(!mode && (codes ? { audio_codes: codes } : { skip_lm })),
        ...(usesLM ? { lm_seed } : {}),
        ...(negativePromptActive(selection, draft, mode) ? { lm_negative_prompt: lm_negative_prompt?.trim() || undefined } : {}),
      } };
    }
    case "musicgen": {
      return { ...(draft.musicgen ? { musicgen: draft.musicgen } : {}), ...(draft.lora ? { lora: draft.lora } : {}) };
    }
    case "minimax": {
      return { ...(draft.minimax ? { minimax: draft.minimax } : {}), ...(draft.lora ? { lora: draft.lora } : {}) };
    }
    case "heartmula": {
      const lora = draft.lora ? { lora: draft.lora } : {};
      if (!draft.heartmula) return lora;
      const { text_chunk_size, infinite_chunk_audio_duration_ms, ...heartmula } = draft.heartmula;
      return { ...lora, heartmula: heartmula.infinite_mode ? { ...heartmula, text_chunk_size, infinite_chunk_audio_duration_ms } : heartmula };
    }
    case "stable_audio": {
      const lora = draft.lora ? { lora: draft.lora } : {};
      if (!draft.stable_audio) return lora;
      const { negative_prompt, ...options } = draft.stable_audio;
      return { ...lora, stable_audio: { ...options, negative_prompt: negativePromptActive(selection, draft) ? negative_prompt?.trim() || undefined : undefined } };
    }
    case "mimetic": {
      const negative = negativePromptActive(selection, draft) && draft.mimetic?.negative_prompt?.trim();
      return negative ? { mimetic: { negative_prompt: negative } } : {};
    }
    default: return key && draft[key] ? { [key]: draft[key] } : {};
  }
}

export function customTimestepsError(value?: string): boolean {
  if (!value) return false;
  const entries = value.split(",").map(part => part.trim());
  const times = entries.map(Number);
  const steps = times.length - Number(times.at(-1) === 0);
  return times.length < 2 || steps > 200 || times.some((time, index) =>
    !entries[index] || !Number.isFinite(time) || time < 0 || time > 1 || (index > 0 && times[index - 1] <= time));
}

export function inferenceProblem(selection: ModelSelection | null | undefined, draft: ModelInferenceDraft, language: string, hasReference: boolean, mode?: RemixMode): string | undefined {
  const key = inferenceOptionKey(selection);
  if (key === "ace" && customTimestepsError(draft.ace?.custom_timesteps)) {
    return language === "de"
      ? "Zeitschritte müssen absteigend zwischen 0 und 1 liegen und dürfen höchstens 200 Schritte ergeben."
      : "Custom timesteps must decrease within 0–1 and use at most 200 steps.";
  }
  const negativePrompt = negativePromptActive(selection, draft, mode)
    ? key === "ace" ? draft.ace?.lm_negative_prompt : key === "stable_audio" ? draft.stable_audio?.negative_prompt : draft.mimetic?.negative_prompt
    : undefined;
  if (negativePrompt && (new TextEncoder().encode(negativePrompt).length > 8192 || negativePrompt.includes("\0"))) {
    return language === "de" ? "Der Negativprompt darf höchstens 8 KiB und keine Nullzeichen enthalten." :
      "The negative prompt may contain up to 8 KiB and no NUL characters.";
  }
  const codes = key === "ace" ? draft.ace?.audio_codes?.trim() : undefined;
  if (codes) {
    const entries = codes.split(",");
    if (codes.length > 24000 || entries.length > 3000 || entries.some(code => !/^\d+$/.test(code.trim()) || Number(code) > 65534)) {
      return language === "de" ? "Gib bis zu 3000 kommagetrennte Audio-Codes von 0 bis 65534 ein." :
        "Enter up to 3000 comma-separated audio codes from 0 to 65534.";
    }
  }
  if (key === "magenta" && draft.magenta) {
    const error = magentaOptionsError(draft.magenta);
    return error && magentaErrorText(error, language);
  }
  if (key === "magnet" && draft.magnet) {
    const error = magnetError(draft.magnet);
    return error && magnetErrorText(error, language);
  }
  let error: string | undefined;
  if (key === "heartmula" && draft.heartmula) error = heartmulaError(draft.heartmula);
  if (key === "mulacover" && draft.mulacover) error = mulacoverError(draft.mulacover, hasReference);
  if (key === "minimax" && draft.minimax) error = minimaxOptionsError(draft.minimax);
  if (key === "text2midi" && draft.text2midi) error = text2midiOptionsError(draft.text2midi);
  return error && (language === "de" ? "Mindestens ein erweiterter Modellparameter liegt außerhalb des zulässigen Bereichs." :
    "An advanced model parameter is outside the supported range.");
}
