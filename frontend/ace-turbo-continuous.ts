import { MAX_EXTENDED_DURATION, MAX_INFERENCE_STEPS } from "./generation-limits";
import type { Generation, ModelSelection } from "./types";

/** Extra ACE fields until #287 lands them on Generation. */
export type AceTurboContinuousSongParams = Generation & {
  guidance_scale?: number;
  custom_timesteps?: string;
  lm_cfg_scale?: number;
  use_cot_caption?: boolean;
};

/** Catalog family. Other turbo families are GitHub #271 / #273 / #274. */
export const FAMILY = "acestep-v15-turbo-continuous";
export const PRECISIONS = ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"] as const;
export const FILES = [
  "acestep-v15-turbo-continuous-BF16.gguf",
  "acestep-v15-turbo-continuous-Q4_K_M.gguf",
  "acestep-v15-turbo-continuous-Q5_K_M.gguf",
  "acestep-v15-turbo-continuous-Q6_K.gguf",
  "acestep-v15-turbo-continuous-Q8_0.gguf",
] as const;
export const WEIGHTS_REVISION = "666ac70204440867d8c01ba4b119cc79c95b370a";
export const ENGINE_SOURCE_REVISION = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";
export const ENGINE_LABEL = "b7ba6d9-sandbox2-steps200";

export const IS_TURBO = true;
export const EXPERT_ONLY = true;
export const OPTIONAL_LM_FAMILIES = ["acestep-5Hz-lm-0.6B", "acestep-5Hz-lm-1.7B", "acestep-5Hz-lm-4B"] as const;
export const DEFAULT_INFERENCE_STEPS = 8;
export const DEFAULT_GUIDANCE_SCALE = 1;
/** Runner auto-shift when omitted. Continuous weights cover 1–5 internally. */
export const ENGINE_AUTO_SHIFT = 3;
export const DEFAULT_LM_TEMPERATURE = 0.85;
export const DEFAULT_LM_CFG_SCALE = 2;
export const DEFAULT_LM_TOP_P = 0.9;
export const DEFAULT_LM_TOP_K = 0;
export const DEFAULT_USE_COT_CAPTION = true;
export const UI_LM_TEMPERATURE_MIN = 0.3;
export const UI_LM_TEMPERATURE_MAX = 1.5;
export const MIN_DURATION = 10;
export const MAX_DURATION = 600;
export const RECOMMENDED_CUSTOM_TIMESTEPS = "0.97,0.76,0.615,0.5,0.395,0.28,0.18,0.085,0";

export type Precision = (typeof PRECISIONS)[number];

export interface AceTurboContinuousRequested {
  inference_steps: number;
  guidance_scale?: number;
  custom_timesteps?: string;
  lm_temperature?: number;
  lm_cfg_scale?: number;
  lm_top_p?: number;
  lm_top_k?: number;
  use_cot_caption?: boolean;
}

export interface AceTurboContinuousEffective {
  inference_steps: number;
  guidance_scale: number;
  custom_timesteps: string;
  lm_temperature: number;
  lm_cfg_scale: number;
  lm_top_p: number;
  lm_top_k: number;
  use_cot_caption: boolean;
}

export interface AceTurboContinuousEditorValues extends AceTurboContinuousEffective {
  restoreModelDefaults: boolean;
}

export function matches(synthesis = ""): boolean {
  const name = synthesis.split(/[/\\]/).pop() ?? synthesis;
  return name.startsWith("acestep-v15-turbo-continuous-") && name.endsWith(".gguf");
}

export function matchesSelection(selection?: ModelSelection | null): boolean {
  return selection?.provider === "ace-step" && matches(selection.synthesis);
}

export function precision(synthesis = ""): Precision | undefined {
  const name = (synthesis.split(/[/\\]/).pop() ?? synthesis)
    .replace(/^acestep-v15-turbo-continuous-/, "")
    .replace(/\.gguf$/, "");
  return PRECISIONS.find(item => item === name);
}

export function lmApplies(taskType = "text2music"): boolean {
  return taskType !== "cover" && taskType !== "cover-nofsq" && taskType !== "lego";
}

export function defaults(): AceTurboContinuousEffective {
  return {
    inference_steps: DEFAULT_INFERENCE_STEPS,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    custom_timesteps: "",
    lm_temperature: DEFAULT_LM_TEMPERATURE,
    lm_cfg_scale: DEFAULT_LM_CFG_SCALE,
    lm_top_p: DEFAULT_LM_TOP_P,
    lm_top_k: DEFAULT_LM_TOP_K,
    use_cot_caption: DEFAULT_USE_COT_CAPTION,
  };
}

export function effectiveSteps(steps?: number | null): number {
  if (steps == null || steps === 0 || !Number.isFinite(steps)) return DEFAULT_INFERENCE_STEPS;
  return Math.max(1, Math.min(MAX_INFERENCE_STEPS, Math.trunc(steps)));
}

function positive(value?: number | null): number | undefined {
  return value != null && Number.isFinite(value) && value > 0 ? value : undefined;
}

export function parseCustomTimesteps(schedule?: string | null): number[] | undefined {
  const raw = schedule?.trim();
  if (!raw) return undefined;
  const values = raw.split(",").map(part => part.trim()).filter(Boolean).map(Number);
  if (values.length < 2 || values.some(value => !Number.isFinite(value) || value < 0 || value > 1)) return undefined;
  if (values.some((value, index) => index > 0 && value >= values[index - 1])) return undefined;
  return values;
}

export function effective(requested: AceTurboContinuousRequested = { inference_steps: 0 }): AceTurboContinuousEffective {
  const fallback = defaults();
  const custom = requested.custom_timesteps?.trim() ?? "";
  const parsed = parseCustomTimesteps(custom);
  return {
    inference_steps: parsed ? parsed.length - 1 : effectiveSteps(requested.inference_steps),
    guidance_scale: positive(requested.guidance_scale) ?? fallback.guidance_scale,
    custom_timesteps: custom,
    lm_temperature: requested.lm_temperature ?? fallback.lm_temperature,
    lm_cfg_scale: positive(requested.lm_cfg_scale) ?? fallback.lm_cfg_scale,
    lm_top_p: positive(requested.lm_top_p) ?? fallback.lm_top_p,
    lm_top_k: requested.lm_top_k ?? fallback.lm_top_k,
    use_cot_caption: requested.use_cot_caption ?? fallback.use_cot_caption,
  };
}

export function validate(requested: AceTurboContinuousRequested): string | undefined {
  if (!Number.isInteger(requested.inference_steps) || requested.inference_steps < 0 || requested.inference_steps > MAX_INFERENCE_STEPS) {
    return "ace_turbo_continuous_invalid_steps";
  }
  if (requested.guidance_scale != null && !(requested.guidance_scale >= 0 && requested.guidance_scale <= 15)) return "ace_turbo_continuous_invalid_guidance";
  if (requested.custom_timesteps?.trim() && !parseCustomTimesteps(requested.custom_timesteps)) return "ace_turbo_continuous_invalid_custom_timesteps";
  if (requested.lm_temperature != null && !(requested.lm_temperature >= 0 && requested.lm_temperature <= 3)) return "ace_turbo_continuous_invalid_lm_temperature";
  if (requested.lm_cfg_scale != null && !(requested.lm_cfg_scale >= 0 && requested.lm_cfg_scale <= 10)) return "ace_turbo_continuous_invalid_lm_cfg";
  if (requested.lm_top_p != null && !(requested.lm_top_p > 0 && requested.lm_top_p <= 1)) return "ace_turbo_continuous_invalid_lm_top_p";
  if (requested.lm_top_k != null && (!Number.isInteger(requested.lm_top_k) || requested.lm_top_k < 0)) return "ace_turbo_continuous_invalid_lm_top_k";
}

/** Restore a stored job. Missing/zero fields keep the defaults that were in force then. */
export function restoreFromSong(params: AceTurboContinuousSongParams = {}): AceTurboContinuousEffective {
  return effective({
    inference_steps: params.inference_steps ?? 0,
    guidance_scale: params.guidance_scale,
    custom_timesteps: params.custom_timesteps,
    lm_temperature: params.lm_temperature,
    lm_cfg_scale: params.lm_cfg_scale,
    use_cot_caption: params.use_cot_caption ?? (params.keep_caption === undefined ? undefined : !params.keep_caption),
  });
}

/** Extra generation fields this family adds on top of the shared ACE editor. */
export function requestFromEditor(values: AceTurboContinuousEditorValues): AceTurboContinuousSongParams {
  return {
    inference_steps: values.inference_steps,
    guidance_scale: values.guidance_scale,
    custom_timesteps: values.custom_timesteps.trim() || undefined,
    lm_temperature: values.lm_temperature,
    lm_cfg_scale: values.lm_cfg_scale,
    keep_caption: !values.use_cot_caption,
  };
}

export function compatibleOnModelChange(previous: AceTurboContinuousSongParams, nextSynthesis: string): AceTurboContinuousSongParams {
  if (!matches(nextSynthesis)) {
    const { guidance_scale: _guidance, custom_timesteps: _schedule, lm_cfg_scale: _cfg, ...rest } = previous;
    return rest;
  }
  const restored = restoreFromSong(previous);
  return { ...previous, ...requestFromEditor({ ...restored, restoreModelDefaults: false }) };
}

export function durationBounds(extended: boolean): { min: number; max: number } {
  return { min: MIN_DURATION, max: extended ? MAX_EXTENDED_DURATION : MAX_DURATION };
}

/** Editor → job → runner regression fixture: 12 steps instead of turbo's 8. */
export const NON_DEFAULT_REGRESSION: AceTurboContinuousEditorValues = {
  inference_steps: 12,
  guidance_scale: 1.5,
  custom_timesteps: "",
  lm_temperature: 0.65,
  lm_cfg_scale: 2.5,
  lm_top_p: DEFAULT_LM_TOP_P,
  lm_top_k: DEFAULT_LM_TOP_K,
  use_cot_caption: false,
  restoreModelDefaults: false,
};
