import { MAX_INFERENCE_STEPS } from "./generation-limits";
import type { Generation, ModelSelection } from "./types";

/** Extra SFX fields until #287 lands them on Generation. */
export type StableSmallSfxSongParams = Generation & {
  cfg_scale?: number;
  guidance_scale?: number;
  sampler_mode?: SamplerMode;
  num_inference_steps?: number;
};

export const FAMILY = "stable-audio-3-small-sfx";
export const PROVIDER = "stable-audio-3";
export const PRECISIONS = ["Q8_0", "F16"] as const;
export const FILES = [
  "stable-audio-3-small-sfx/stable-audio-3-small-sfx-q8_0.gguf",
  "stable-audio-3-small-sfx/stable-audio-3-small-sfx-f16.gguf",
] as const;
export const SYNTHESIS = [
  "stable-audio-3-small-sfx-q8_0",
  "stable-audio-3-small-sfx-f16",
] as const;
export const PINNED_RUNTIME_REVISION = "61c7838baf1f7f34769b5b7bd369c0d78edf9535";
export const PINNED_CHECKPOINT_REVISION = "05ca3857881c94a2b84026b1111c537d78f5f9f0";
export const PINNED_GGUF_REVISION = "33120a4cfdf0d56786db934a03a093d4675de938";

export const AUDIO_TASK = "sfx";
export const AUDIO_MODES = ["prompt_generation"] as const;
export const SESSION_MODE = "offline";
export const SAMPLER_MODES = ["pingpong", "euler"] as const;
export type SamplerMode = (typeof SAMPLER_MODES)[number];

export const MIN_DURATION = 5;
export const MAX_DURATION = 10;
export const DEFAULT_DURATION = 8;
export const DEFAULT_STEPS = 8;
export const DEFAULT_GUIDANCE = 1;
export const DEFAULT_SAMPLER_MODE: SamplerMode = "pingpong";
export const MIN_GUIDANCE = 0;
export const MAX_GUIDANCE = 15;
export const MAX_SEED = 2_147_483_647;

export interface StableSmallSfxRequested {
  duration: number;
  inference_steps: number;
  guidance_scale?: number;
  sampler_mode?: SamplerMode;
  seed?: number;
}

export interface StableSmallSfxEffective {
  duration: number;
  inference_steps: number;
  guidance_scale: number;
  sampler_mode: SamplerMode;
  audio_task: typeof AUDIO_TASK;
  session_mode: typeof SESSION_MODE;
}

export interface StableSmallSfxEditorValues extends StableSmallSfxEffective {
  restoreModelDefaults: boolean;
}

export function matches(synthesis = ""): boolean {
  const name = synthesis.split(/[/\\]/).pop() ?? synthesis;
  return name.includes("stable-audio-3-small-sfx");
}

export function matchesSelection(selection?: ModelSelection | null): boolean {
  return selection?.provider === PROVIDER && matches(selection.synthesis);
}

export function precision(synthesis = ""): (typeof PRECISIONS)[number] | undefined {
  const name = (synthesis.split(/[/\\]/).pop() ?? synthesis).toLowerCase();
  if (name.includes("q8_0")) return "Q8_0";
  if (name.includes("f16")) return "F16";
}

export function durationBounds(): { min: number; max: number } {
  return { min: MIN_DURATION, max: MAX_DURATION };
}

export function clampDuration(duration: number): number {
  return Math.min(MAX_DURATION, Math.max(MIN_DURATION, duration));
}

export function effectiveSteps(steps?: number | null): number {
  if (steps == null || steps === 0 || !Number.isFinite(steps)) return DEFAULT_STEPS;
  return Math.max(1, Math.min(MAX_INFERENCE_STEPS, Math.trunc(steps)));
}

export function defaults(): StableSmallSfxEffective {
  return {
    duration: DEFAULT_DURATION,
    inference_steps: DEFAULT_STEPS,
    guidance_scale: DEFAULT_GUIDANCE,
    sampler_mode: DEFAULT_SAMPLER_MODE,
    audio_task: AUDIO_TASK,
    session_mode: SESSION_MODE,
  };
}

export function effective(requested: StableSmallSfxRequested): StableSmallSfxEffective {
  const sampler = requested.sampler_mode && SAMPLER_MODES.includes(requested.sampler_mode)
    ? requested.sampler_mode
    : DEFAULT_SAMPLER_MODE;
  return {
    duration: clampDuration(requested.duration || DEFAULT_DURATION),
    inference_steps: effectiveSteps(requested.inference_steps),
    guidance_scale: requested.guidance_scale == null || !Number.isFinite(requested.guidance_scale)
      ? DEFAULT_GUIDANCE
      : requested.guidance_scale,
    sampler_mode: sampler,
    audio_task: AUDIO_TASK,
    session_mode: SESSION_MODE,
  };
}

export function validate(requested: StableSmallSfxRequested): string | undefined {
  if (!Number.isFinite(requested.duration) || requested.duration < MIN_DURATION || requested.duration > MAX_DURATION) {
    return "stable_small_sfx_invalid_duration";
  }
  if (requested.inference_steps !== 0 && (requested.inference_steps < 1 || requested.inference_steps > MAX_INFERENCE_STEPS)) {
    return "stable_small_sfx_invalid_steps";
  }
  if (requested.guidance_scale != null && !(requested.guidance_scale >= MIN_GUIDANCE && requested.guidance_scale <= MAX_GUIDANCE)) {
    return "stable_small_sfx_invalid_guidance";
  }
  if (requested.sampler_mode != null && !SAMPLER_MODES.includes(requested.sampler_mode)) {
    return "stable_small_sfx_invalid_sampler";
  }
  if (requested.seed != null && requested.seed !== -1 && (requested.seed < 0 || requested.seed > MAX_SEED)) {
    return "stable_small_sfx_invalid_seed";
  }
}

export function restoreFromSong(params: StableSmallSfxSongParams): StableSmallSfxEditorValues {
  return {
    ...effective({
      duration: params.duration ?? DEFAULT_DURATION,
      inference_steps: params.inference_steps ?? params.num_inference_steps ?? 0,
      guidance_scale: params.cfg_scale ?? params.guidance_scale,
      sampler_mode: params.sampler_mode,
    }),
    restoreModelDefaults: false,
  };
}

/** Shared request fields plus SFX sampler until #287 types them. */
export function requestFromEditor(values: StableSmallSfxEditorValues): Pick<Generation, "duration" | "inference_steps"> & {
  cfg_scale: number;
  guidance_scale: number;
  sampler_mode: SamplerMode;
} {
  const stored = effective(values);
  return {
    duration: stored.duration,
    inference_steps: stored.inference_steps,
    cfg_scale: stored.guidance_scale,
    guidance_scale: stored.guidance_scale,
    sampler_mode: stored.sampler_mode,
  };
}

export function compatibleOnModelChange<T extends StableSmallSfxSongParams>(previous: T, nextSynthesis: string): T {
  if (matches(nextSynthesis)) return previous;
  const { cfg_scale: _cfg, guidance_scale: _guidance, sampler_mode: _sampler, ...rest } = previous;
  return rest as T;
}

export const NON_DEFAULT_REGRESSION: StableSmallSfxEditorValues = {
  duration: 7,
  inference_steps: 12,
  guidance_scale: 4.5,
  sampler_mode: "euler",
  audio_task: AUDIO_TASK,
  session_mode: SESSION_MODE,
  restoreModelDefaults: false,
};
