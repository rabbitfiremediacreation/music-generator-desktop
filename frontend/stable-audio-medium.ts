import { MAX_INFERENCE_STEPS } from "./generation-limits";
import type { Generation, ModelSelection } from "./types";

/** Extra Medium fields until #287 lands them on Generation. */
export type StableAudioMediumSongParams = Generation & {
  guidance_scale?: number;
  apg_scale?: number;
  sampler_mode?: SamplerMode;
  negative_prompt?: string;
  audio_input?: string;
  audio_input_kind?: AudioInputKind;
  init_noise_level?: number;
  inpaint_mask_start_sec?: string;
  inpaint_mask_end_sec?: string;
  stable_audio?: {
    guidance_scale?: number;
    apg_scale?: number;
    sampler_mode?: SamplerMode;
    negative_prompt?: string;
    audio_input?: string;
    audio_input_kind?: AudioInputKind;
    init_noise_level?: number;
    inpaint_mask_start_sec?: string;
    inpaint_mask_end_sec?: string;
  };
};

export const FAMILY = "stable-audio-3-medium";
export const PROVIDER = "stable-audio-3";
export const RUNTIME_NAME = "audio.cpp 0.9.5";
export const RUNTIME_REVISION = "61c7838baf1f7f34769b5b7bd369c0d78edf9535";
export const CHECKPOINT_REVISION = "d4d3579395a8ac0df4ab13b5b1d7138ce7290f81";
export const GGUF_REVISION = "33120a4cfdf0d56786db934a03a093d4675de938";

export const SYNTHESIS = {
  native: "stable-audio-3-medium",
  q8_0: "stable-audio-3-medium-q8_0",
  f16: "stable-audio-3-medium-f16",
} as const;

export const PRECISIONS = ["Safetensors", "Q8_0", "F16"] as const;
export type Precision = (typeof PRECISIONS)[number];

export const MIN_DURATION = 5;
export const MAX_DURATION = 380;
export const DEFAULT_DURATION = 120;
export const MAX_SEED = 2_147_483_647;
export const DEFAULT_INFERENCE_STEPS = 8;
export const DEFAULT_GUIDANCE_SCALE = 1;
export const DEFAULT_APG_SCALE = 1;
export const DEFAULT_SAMPLER_MODE = "pingpong";
export const SAMPLER_MODES = ["pingpong", "euler"] as const;
export type SamplerMode = (typeof SAMPLER_MODES)[number];
export const DEFAULT_AUDIO_INPUT_KIND = "init_audio";
export const AUDIO_INPUT_KINDS = ["init_audio", "inpaint_audio"] as const;
export type AudioInputKind = (typeof AUDIO_INPUT_KINDS)[number];
export const DEFAULT_INIT_NOISE_LEVEL = 1;

export interface StableAudioMediumEffective {
  duration: number;
  seed: number;
  inference_steps: number;
  guidance_scale: number;
  apg_scale: number;
  sampler_mode: SamplerMode;
  negative_prompt: string;
  audio_input: string;
  audio_input_kind: AudioInputKind | "";
  init_noise_level: number;
  inpaint_mask_start_sec: string;
  inpaint_mask_end_sec: string;
}

export interface StableAudioMediumEditorValues extends StableAudioMediumEffective {
  restoreModelDefaults: boolean;
}

function nested(params: StableAudioMediumSongParams) {
  return params.stable_audio ?? {};
}

export function matches(synthesis = ""): boolean {
  const name = synthesis.split(/[/\\]/).pop() ?? synthesis;
  return name === SYNTHESIS.native || name === SYNTHESIS.q8_0 || name === SYNTHESIS.f16;
}

export function matchesSelection(selection?: ModelSelection | null): boolean {
  return selection?.provider === PROVIDER && matches(selection.synthesis);
}

export function precision(synthesis = ""): Precision | undefined {
  const name = synthesis.split(/[/\\]/).pop() ?? synthesis;
  if (name === SYNTHESIS.native) return "Safetensors";
  if (name === SYNTHESIS.q8_0) return "Q8_0";
  if (name === SYNTHESIS.f16) return "F16";
}

export function defaults(): StableAudioMediumEffective {
  return {
    duration: DEFAULT_DURATION,
    seed: -1,
    inference_steps: DEFAULT_INFERENCE_STEPS,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    apg_scale: DEFAULT_APG_SCALE,
    sampler_mode: DEFAULT_SAMPLER_MODE,
    negative_prompt: "",
    audio_input: "",
    audio_input_kind: "",
    init_noise_level: DEFAULT_INIT_NOISE_LEVEL,
    inpaint_mask_start_sec: "",
    inpaint_mask_end_sec: "",
  };
}

export function effectiveSteps(steps?: number | null): number {
  if (steps == null || steps === 0 || !Number.isFinite(steps)) return DEFAULT_INFERENCE_STEPS;
  return Math.max(1, Math.min(MAX_INFERENCE_STEPS, Math.trunc(steps)));
}

function finite(value: unknown): number | undefined {
  return typeof value === "number" && Number.isFinite(value) ? value : undefined;
}

export function durationBounds(): { min: number; max: number } {
  return { min: MIN_DURATION, max: MAX_DURATION };
}

export function clampDuration(duration: number): number {
  if (!Number.isFinite(duration)) return DEFAULT_DURATION;
  return Math.min(MAX_DURATION, Math.max(MIN_DURATION, duration));
}

export function effective(params: StableAudioMediumSongParams = {}): StableAudioMediumEffective {
  const extra = nested(params);
  const fallback = defaults();
  const sampler = extra.sampler_mode ?? params.sampler_mode;
  const kind = extra.audio_input_kind ?? params.audio_input_kind;
  return {
    duration: clampDuration(params.duration ?? fallback.duration),
    seed: params.seed ?? fallback.seed,
    inference_steps: effectiveSteps(params.inference_steps),
    guidance_scale: finite(extra.guidance_scale) ?? finite(params.guidance_scale) ?? fallback.guidance_scale,
    apg_scale: finite(extra.apg_scale) ?? finite(params.apg_scale) ?? fallback.apg_scale,
    sampler_mode: SAMPLER_MODES.find(mode => mode === sampler) ?? fallback.sampler_mode,
    negative_prompt: extra.negative_prompt ?? params.negative_prompt ?? "",
    audio_input: extra.audio_input ?? params.audio_input ?? params.reference_audio ?? "",
    audio_input_kind: AUDIO_INPUT_KINDS.find(mode => mode === kind) ?? (extra.audio_input || params.audio_input || params.reference_audio ? DEFAULT_AUDIO_INPUT_KIND : ""),
    init_noise_level: finite(extra.init_noise_level) ?? finite(params.init_noise_level) ?? fallback.init_noise_level,
    inpaint_mask_start_sec: extra.inpaint_mask_start_sec ?? params.inpaint_mask_start_sec ?? "",
    inpaint_mask_end_sec: extra.inpaint_mask_end_sec ?? params.inpaint_mask_end_sec ?? "",
  };
}

export function validate(values: Partial<StableAudioMediumEffective> & { inference_steps: number }): string | undefined {
  if (values.duration != null && !(values.duration >= MIN_DURATION && values.duration <= MAX_DURATION)) {
    return "stable_audio_medium_invalid_duration";
  }
  if (values.seed != null && values.seed !== -1 && !(values.seed >= 0 && values.seed <= MAX_SEED)) {
    return "stable_audio_medium_invalid_seed";
  }
  if (!Number.isInteger(values.inference_steps) || values.inference_steps < 0 || values.inference_steps > MAX_INFERENCE_STEPS) {
    return "stable_audio_medium_invalid_steps";
  }
  if (values.guidance_scale != null && !(values.guidance_scale >= 0 && values.guidance_scale <= 20)) {
    return "stable_audio_medium_invalid_guidance";
  }
  if (values.apg_scale != null && !(values.apg_scale >= 0 && values.apg_scale <= 20)) {
    return "stable_audio_medium_invalid_apg";
  }
  if (values.sampler_mode != null && !SAMPLER_MODES.includes(values.sampler_mode)) {
    return "stable_audio_medium_invalid_sampler";
  }
  if (values.audio_input_kind && !AUDIO_INPUT_KINDS.includes(values.audio_input_kind)) {
    return "stable_audio_medium_invalid_audio_kind";
  }
  if (values.audio_input_kind && !values.audio_input) return "stable_audio_medium_audio_required";
  if (values.init_noise_level != null && !(values.init_noise_level >= 0 && values.init_noise_level <= 1)) {
    return "stable_audio_medium_invalid_init_noise";
  }
  if (values.audio_input_kind === "inpaint_audio" && (!values.inpaint_mask_start_sec || !values.inpaint_mask_end_sec)) {
    return "stable_audio_medium_inpaint_mask_required";
  }
}

/** Restore a stored job. Missing or zero steps keep the 8-step runner auto that actually ran. */
export function restoreFromSong(params: StableAudioMediumSongParams = {}): StableAudioMediumEffective {
  return effective(params);
}

export function requestFromEditor(values: StableAudioMediumEditorValues): StableAudioMediumSongParams {
  const request: StableAudioMediumSongParams = {
    duration: values.duration,
    inference_steps: values.inference_steps,
    seed: values.seed,
    stable_audio: {
      guidance_scale: values.guidance_scale,
      apg_scale: values.apg_scale,
      sampler_mode: values.sampler_mode,
    },
  };
  if (values.negative_prompt.trim()) request.stable_audio!.negative_prompt = values.negative_prompt.trim();
  if (values.audio_input && values.audio_input_kind) {
    request.reference_audio = values.audio_input;
    request.stable_audio!.audio_input = values.audio_input;
    request.stable_audio!.audio_input_kind = values.audio_input_kind;
    request.stable_audio!.init_noise_level = values.init_noise_level;
    if (values.audio_input_kind === "inpaint_audio") {
      request.stable_audio!.inpaint_mask_start_sec = values.inpaint_mask_start_sec;
      request.stable_audio!.inpaint_mask_end_sec = values.inpaint_mask_end_sec;
    }
  }
  return request;
}

export function compatibleOnModelChange(previous: StableAudioMediumSongParams, nextSynthesis: string): StableAudioMediumSongParams {
  if (!matches(nextSynthesis)) {
    const { guidance_scale: _guidance, apg_scale: _apg, sampler_mode: _sampler, stable_audio: _nested, ...rest } = previous;
    return rest;
  }
  const restored = restoreFromSong(previous);
  return { ...previous, ...requestFromEditor({ ...restored, restoreModelDefaults: false }) };
}

/** Editor → job → runner regression fixture: 16 steps and CFG 2 instead of 8 / 1. */
export const NON_DEFAULT_REGRESSION: StableAudioMediumEditorValues = {
  duration: 45,
  seed: 7,
  inference_steps: 16,
  guidance_scale: 2,
  apg_scale: 1.5,
  sampler_mode: "euler",
  negative_prompt: "",
  audio_input: "",
  audio_input_kind: "",
  init_noise_level: DEFAULT_INIT_NOISE_LEVEL,
  inpaint_mask_start_sec: "",
  inpaint_mask_end_sec: "",
  restoreModelDefaults: false,
};
