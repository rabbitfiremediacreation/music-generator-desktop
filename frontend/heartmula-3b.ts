import { MAX_INFERENCE_STEPS } from "./generation-limits";
import type { Generation, ModelSelection } from "./types";

/** Nested HeartMuLa sampling until #287 lands `heartmula` on Generation. */
export type HeartMuLa3BSongParams = Generation & {
  heartmula?: HeartMuLa3BRequested;
};

export const FAMILY = "heartmula-oss-3b";
export const PRECISIONS = ["Q8_0", "F16"] as const;
export const SYNTHESIS = {
  Q8_0: "heartmula-oss-3b-q8_0",
  F16: "heartmula-oss-3b-f16",
} as const;
export const FILES = [
  "heartmula-gguf/HeartMuLa-oss-3B-Q8_0.gguf",
  "heartmula-gguf/HeartMuLa-oss-3B-F16.gguf",
] as const;
export const WEIGHTS_REVISION = "33120a4cfdf0d56786db934a03a093d4675de938";
export const BASE_REVISION = "08d8474addce81ccee5f7d3a67a639bfc1f3bce3";
export const RUNTIME_REVISION = "61c7838baf1f7f34769b5b7bd369c0d78edf9535";

export const MIN_DURATION = 5;
export const MAX_DURATION = 240;
export const LEGACY_MAX_DURATION = 30;
export const RUNNER_DEFAULT_DURATION = 120;
export const DEFAULT_TEMPERATURE = 1;
export const DEFAULT_TOP_K = 50;
export const DEFAULT_GUIDANCE_SCALE = 1.5;
export const DEFAULT_CODEC_DURATION_SEC = 29.76;
export const DEFAULT_NUM_INFERENCE_STEPS = 10;
export const DEFAULT_CODEC_GUIDANCE_SCALE = 1.25;
export const DEFAULT_INFINITE_MODE = false;
export const DEFAULT_TEXT_CHUNK_SIZE = 4096;
export const DEFAULT_INFINITE_CHUNK_AUDIO_DURATION_MS = 240_000;
/** Spec default is false. Legacy jobs always launched with memory saver on. */
export const DEFAULT_MEM_SAVER = true;
export const RUNNER_DEFAULT_MEM_SAVER = false;

export type Precision = (typeof PRECISIONS)[number];

export interface HeartMuLa3BRequested {
  temperature?: number;
  top_k?: number;
  guidance_scale?: number;
  codec_duration_sec?: number;
  num_inference_steps?: number;
  codec_guidance_scale?: number;
  infinite_mode?: boolean;
  text_chunk_size?: number;
  infinite_chunk_audio_duration_ms?: number;
  mem_saver?: boolean;
}

export interface HeartMuLa3BEffective {
  temperature: number;
  top_k: number;
  guidance_scale: number;
  codec_duration_sec: number;
  num_inference_steps: number;
  codec_guidance_scale: number;
  infinite_mode: boolean;
  text_chunk_size: number;
  infinite_chunk_audio_duration_ms: number;
  mem_saver: boolean;
}

export interface HeartMuLa3BEditorValues extends HeartMuLa3BEffective {
  restoreModelDefaults: boolean;
}

export function matches(synthesis = ""): boolean {
  return synthesis === SYNTHESIS.Q8_0 || synthesis === SYNTHESIS.F16;
}

export function matchesSelection(selection?: ModelSelection | null): boolean {
  return selection?.provider === "heartmula" && matches(selection.synthesis);
}

export function precision(synthesis = ""): Precision | undefined {
  if (synthesis === SYNTHESIS.Q8_0) return "Q8_0";
  if (synthesis === SYNTHESIS.F16) return "F16";
}

export function defaults(): HeartMuLa3BEffective {
  return {
    temperature: DEFAULT_TEMPERATURE,
    top_k: DEFAULT_TOP_K,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    codec_duration_sec: DEFAULT_CODEC_DURATION_SEC,
    num_inference_steps: DEFAULT_NUM_INFERENCE_STEPS,
    codec_guidance_scale: DEFAULT_CODEC_GUIDANCE_SCALE,
    infinite_mode: DEFAULT_INFINITE_MODE,
    text_chunk_size: DEFAULT_TEXT_CHUNK_SIZE,
    infinite_chunk_audio_duration_ms: DEFAULT_INFINITE_CHUNK_AUDIO_DURATION_MS,
    mem_saver: DEFAULT_MEM_SAVER,
  };
}

function positive(value?: number | null): number | undefined {
  return value != null && Number.isFinite(value) && value > 0 ? value : undefined;
}

/** New-job / reset values. Omitted sampling uses the pinned audio.cpp request defaults. */
export function effective(requested: HeartMuLa3BRequested = {}): HeartMuLa3BEffective {
  const fallback = defaults();
  return {
    temperature: positive(requested.temperature) ?? fallback.temperature,
    top_k: requested.top_k && requested.top_k >= 1 ? Math.trunc(requested.top_k) : fallback.top_k,
    guidance_scale: positive(requested.guidance_scale) ?? fallback.guidance_scale,
    codec_duration_sec: positive(requested.codec_duration_sec) ?? fallback.codec_duration_sec,
    num_inference_steps: requested.num_inference_steps && requested.num_inference_steps >= 1
      ? Math.min(MAX_INFERENCE_STEPS, Math.trunc(requested.num_inference_steps))
      : fallback.num_inference_steps,
    codec_guidance_scale: positive(requested.codec_guidance_scale) ?? fallback.codec_guidance_scale,
    infinite_mode: requested.infinite_mode ?? fallback.infinite_mode,
    text_chunk_size: requested.text_chunk_size && requested.text_chunk_size >= 1
      ? Math.trunc(requested.text_chunk_size)
      : fallback.text_chunk_size,
    infinite_chunk_audio_duration_ms: requested.infinite_chunk_audio_duration_ms && requested.infinite_chunk_audio_duration_ms >= 1
      ? Math.trunc(requested.infinite_chunk_audio_duration_ms)
      : fallback.infinite_chunk_audio_duration_ms,
    mem_saver: requested.mem_saver ?? fallback.mem_saver,
  };
}

/** Historical jobs without `heartmula` used the same pinned request defaults plus mem_saver=true. */
export function restoreFromSong(params: HeartMuLa3BSongParams = {}): HeartMuLa3BEffective {
  return effective(params.heartmula ?? {});
}

export function validate(requested: HeartMuLa3BRequested): string | undefined {
  if (requested.temperature != null && !(requested.temperature > 0 && Number.isFinite(requested.temperature))) {
    return "heartmula_3b_invalid_temperature";
  }
  if (requested.top_k != null && (!Number.isInteger(requested.top_k) || requested.top_k < 1)) {
    return "heartmula_3b_invalid_top_k";
  }
  if (requested.guidance_scale != null && !(requested.guidance_scale > 0 && Number.isFinite(requested.guidance_scale))) {
    return "heartmula_3b_invalid_guidance";
  }
  if (requested.codec_duration_sec != null && !(requested.codec_duration_sec > 0 && Number.isFinite(requested.codec_duration_sec))) {
    return "heartmula_3b_invalid_codec_duration";
  }
  if (requested.num_inference_steps != null && (!Number.isInteger(requested.num_inference_steps) || requested.num_inference_steps < 1 || requested.num_inference_steps > MAX_INFERENCE_STEPS)) {
    return "heartmula_3b_invalid_steps";
  }
  if (requested.codec_guidance_scale != null && !(requested.codec_guidance_scale > 0 && Number.isFinite(requested.codec_guidance_scale))) {
    return "heartmula_3b_invalid_codec_guidance";
  }
  if (requested.text_chunk_size != null && (!Number.isInteger(requested.text_chunk_size) || requested.text_chunk_size < 1)) {
    return "heartmula_3b_invalid_text_chunk";
  }
  if (requested.infinite_chunk_audio_duration_ms != null && (!Number.isInteger(requested.infinite_chunk_audio_duration_ms) || requested.infinite_chunk_audio_duration_ms < 1)) {
    return "heartmula_3b_invalid_infinite_chunk";
  }
}

export function requestFromEditor(values: HeartMuLa3BEditorValues): Pick<HeartMuLa3BSongParams, "heartmula"> {
  const { restoreModelDefaults: _restore, ...heartmula } = values;
  return { heartmula };
}

export function compatibleOnModelChange(previous: HeartMuLa3BSongParams, nextSynthesis: string): HeartMuLa3BSongParams {
  if (!matches(nextSynthesis)) {
    const { heartmula: _dropped, ...rest } = previous;
    return rest;
  }
  return { ...previous, ...requestFromEditor({ ...restoreFromSong(previous), restoreModelDefaults: false }) };
}

export function durationBounds(): { min: number; max: number } {
  return { min: MIN_DURATION, max: MAX_DURATION };
}

/** Editor → job → runner regression: temperature 0.8 instead of the pinned 1.0. */
export const NON_DEFAULT_REGRESSION: HeartMuLa3BEditorValues = {
  ...defaults(),
  temperature: 0.8,
  restoreModelDefaults: false,
};

export function runnerRequestOptions(values: HeartMuLa3BEffective): string[] {
  const options = [
    `temperature=${values.temperature}`,
    `top_k=${values.top_k}`,
    `guidance_scale=${values.guidance_scale}`,
    `codec_duration_sec=${values.codec_duration_sec}`,
    `num_inference_steps=${values.num_inference_steps}`,
    `codec_guidance_scale=${values.codec_guidance_scale}`,
    `infinite_mode=${values.infinite_mode}`,
  ];
  if (values.infinite_mode) {
    options.push(`text_chunk_size=${values.text_chunk_size}`);
    options.push(`infinite_chunk_audio_duration_ms=${values.infinite_chunk_audio_duration_ms}`);
  }
  return options;
}
