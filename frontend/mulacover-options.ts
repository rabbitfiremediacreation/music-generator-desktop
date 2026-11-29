import { MAX_INFERENCE_STEPS } from "./generation-limits";
import type { Generation, ModelSelection } from "./types";

/** Nested MuLaCover sampling until #287 lands `mulacover` on Generation. */
export type MulacoverSongParams = Generation & {
  mulacover?: MulacoverRequested;
};

export const FAMILY = "MuLaCover";
export const PRECISIONS = ["Q8_0", "F16"] as const;
export const SYNTHESIS = {
  Q8_0: "mulacover-noncommercial",
  F16: "mulacover-noncommercial-f16",
} as const;
export const FILES = [
  "mulacover/MuLaCover-Q8_0.gguf",
  "mulacover/MuLaCover-F16.gguf",
] as const;
export const WEIGHTS_REVISION = "57de533382ad47d5527e7562d1f80c41f769553b";
export const BASE_REVISION = "0f5ca612a41134738a14a28f95ed80bfa9b52adc";
export const RUNTIME_REVISION = "61c7838baf1f7f34769b5b7bd369c0d78edf9535";

export const MIN_DURATION = 10;
export const MAX_DURATION = 180;
export const RUNNER_DEFAULT_DURATION = 300;
export const DEFAULT_TEMPERATURE = 1;
export const DEFAULT_TOP_K = 250;
export const DEFAULT_GUIDANCE_SCALE = 1.5;
export const DEFAULT_NUM_INFERENCE_STEPS = 10;
export const DEFAULT_CODEC_GUIDANCE_SCALE = 1.25;
export const LAUNCHER_THREADS = 4;

export type Precision = (typeof PRECISIONS)[number];
export type ReferenceMode = "audio" | "midi";

export interface MulacoverRequested {
  temperature?: number;
  top_k?: number;
  guidance_scale?: number;
  num_inference_steps?: number;
  codec_guidance_scale?: number;
  bpm?: number;
  melody_file?: string;
  chord_file?: string;
  drum_file?: string;
}

export interface MulacoverEffective {
  reference_mode: ReferenceMode;
  temperature: number;
  top_k: number;
  guidance_scale: number;
  num_inference_steps: number;
  codec_guidance_scale: number;
  bpm?: number;
  melody_file?: string;
  chord_file?: string;
  drum_file?: string;
}

export interface MulacoverEditorValues extends MulacoverEffective {
  restoreModelDefaults: boolean;
}

export function matches(synthesis = ""): boolean {
  return synthesis === SYNTHESIS.Q8_0 || synthesis === SYNTHESIS.F16;
}

export function matchesSelection(selection?: ModelSelection | null): boolean {
  return selection?.provider === "mulacover" && matches(selection.synthesis);
}

export function precision(synthesis = ""): Precision | undefined {
  if (synthesis === SYNTHESIS.Q8_0) return "Q8_0";
  if (synthesis === SYNTHESIS.F16) return "F16";
}

export function defaults(): MulacoverEffective {
  return {
    reference_mode: "audio",
    temperature: DEFAULT_TEMPERATURE,
    top_k: DEFAULT_TOP_K,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    num_inference_steps: DEFAULT_NUM_INFERENCE_STEPS,
    codec_guidance_scale: DEFAULT_CODEC_GUIDANCE_SCALE,
  };
}

function positive(value?: number | null): number | undefined {
  return value != null && Number.isFinite(value) && value > 0 ? value : undefined;
}

function path(value?: string | null): string | undefined {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
}

/** New-job / reset values. Omitted sampling uses the pinned audio.cpp request defaults. */
export function effective(requested: MulacoverRequested = {}, params: MulacoverSongParams = {}): MulacoverEffective {
  const fallback = defaults();
  const melody = path(requested.melody_file);
  const chord = path(requested.chord_file);
  const drum = path(requested.drum_file);
  const midi = Boolean(melody || chord || drum);
  return {
    reference_mode: midi ? "midi" : "audio",
    temperature: positive(requested.temperature) ?? fallback.temperature,
    top_k: requested.top_k && requested.top_k >= 1 ? Math.trunc(requested.top_k) : fallback.top_k,
    guidance_scale: positive(requested.guidance_scale) ?? positive(params.cfg_scale) ?? fallback.guidance_scale,
    num_inference_steps: requested.num_inference_steps && requested.num_inference_steps >= 1
      ? Math.min(MAX_INFERENCE_STEPS, Math.trunc(requested.num_inference_steps))
      : params.inference_steps && params.inference_steps >= 1
        ? Math.min(MAX_INFERENCE_STEPS, Math.trunc(params.inference_steps))
        : fallback.num_inference_steps,
    codec_guidance_scale: positive(requested.codec_guidance_scale) ?? fallback.codec_guidance_scale,
    bpm: midi ? undefined : positive(requested.bpm),
    melody_file: melody,
    chord_file: chord,
    drum_file: drum,
  };
}

/** Historical jobs without `mulacover` used the same pinned request defaults. */
export function restoreFromSong(params: MulacoverSongParams = {}): MulacoverEffective {
  return effective(params.mulacover ?? {}, params);
}

export function errorText(code: string | undefined): string | undefined {
  switch (code) {
    case "mulacover_invalid_temperature":
      return "Temperature must be greater than 0";
    case "mulacover_invalid_top_k":
      return "Top-k must be an integer of at least 1";
    case "mulacover_invalid_guidance":
      return "Guidance must be greater than 0";
    case "mulacover_invalid_steps":
      return `Codec steps must be an integer from 1 to ${MAX_INFERENCE_STEPS}`;
    case "mulacover_invalid_codec_guidance":
      return "Codec guidance must be greater than 0";
    case "mulacover_invalid_bpm":
      return "Reference BPM must be greater than 0";
    case "mulacover_midi_requires_melody_and_chords":
      return "MIDI conditioning needs melody and chord files";
    case "mulacover_midi_exclusive":
      return "MIDI conditioning cannot be mixed with reference audio";
    case "mulacover_bpm_audio_only":
      return "Reference BPM is only used with WAV conditioning";
    default:
      return code;
  }
}

export function validate(requested: MulacoverRequested, hasReferenceAudio = false): string | undefined {
  if (requested.temperature != null && !(requested.temperature > 0 && Number.isFinite(requested.temperature))) {
    return "mulacover_invalid_temperature";
  }
  if (requested.top_k != null && (!Number.isInteger(requested.top_k) || requested.top_k < 1)) {
    return "mulacover_invalid_top_k";
  }
  if (requested.guidance_scale != null && !(requested.guidance_scale > 0 && Number.isFinite(requested.guidance_scale))) {
    return "mulacover_invalid_guidance";
  }
  if (requested.num_inference_steps != null && (!Number.isInteger(requested.num_inference_steps) || requested.num_inference_steps < 1 || requested.num_inference_steps > MAX_INFERENCE_STEPS)) {
    return "mulacover_invalid_steps";
  }
  if (requested.codec_guidance_scale != null && !(requested.codec_guidance_scale > 0 && Number.isFinite(requested.codec_guidance_scale))) {
    return "mulacover_invalid_codec_guidance";
  }
  if (requested.bpm != null && !(requested.bpm > 0 && Number.isFinite(requested.bpm))) {
    return "mulacover_invalid_bpm";
  }
  const melody = path(requested.melody_file);
  const chord = path(requested.chord_file);
  const drum = path(requested.drum_file);
  const midi = Boolean(melody || chord || drum);
  if (midi && (!melody || !chord)) return "mulacover_midi_requires_melody_and_chords";
  if (midi && hasReferenceAudio) return "mulacover_midi_exclusive";
  if (midi && requested.bpm != null) return "mulacover_bpm_audio_only";
}

export function requestFromEditor(values: MulacoverEditorValues): Pick<MulacoverSongParams, "mulacover"> {
  const { restoreModelDefaults: _restore, reference_mode: _mode, ...mulacover } = values;
  const payload: MulacoverRequested = {
    temperature: mulacover.temperature,
    top_k: mulacover.top_k,
    guidance_scale: mulacover.guidance_scale,
    num_inference_steps: mulacover.num_inference_steps,
    codec_guidance_scale: mulacover.codec_guidance_scale,
  };
  if (mulacover.bpm) payload.bpm = mulacover.bpm;
  if (mulacover.melody_file) payload.melody_file = mulacover.melody_file;
  if (mulacover.chord_file) payload.chord_file = mulacover.chord_file;
  if (mulacover.drum_file) payload.drum_file = mulacover.drum_file;
  return { mulacover: payload };
}

export function compatibleOnModelChange(previous: MulacoverSongParams, nextSynthesis: string): MulacoverSongParams {
  if (!matches(nextSynthesis)) {
    const { mulacover: _dropped, ...rest } = previous;
    return rest;
  }
  return { ...previous, ...requestFromEditor({ ...restoreFromSong(previous), restoreModelDefaults: false }) };
}

export function durationBounds(): { min: number; max: number } {
  return { min: MIN_DURATION, max: MAX_DURATION };
}

/** Editor → job → runner regression: temperature 0.7 instead of the pinned 1.0. */
export const NON_DEFAULT_REGRESSION: MulacoverEditorValues = {
  ...defaults(),
  temperature: 0.7,
  num_inference_steps: 20,
  restoreModelDefaults: false,
};

export function runnerRequestOptions(values: MulacoverEffective): string[] {
  const options = [
    `temperature=${values.temperature}`,
    `top_k=${values.top_k}`,
    `guidance_scale=${values.guidance_scale}`,
    `num_inference_steps=${values.num_inference_steps}`,
    `codec_guidance_scale=${values.codec_guidance_scale}`,
  ];
  if (values.bpm) options.push(`bpm=${values.bpm}`);
  if (values.melody_file) options.push(`melody_file=${values.melody_file}`);
  if (values.chord_file) options.push(`chord_file=${values.chord_file}`);
  if (values.drum_file) options.push(`drum_file=${values.drum_file}`);
  return options;
}
