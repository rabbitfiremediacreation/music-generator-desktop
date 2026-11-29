import { MAX_EXTENDED_DURATION, MAX_INFERENCE_STEPS } from "./generation-limits";
import type { Generation, ModelSelection } from "./types";

/** Extra ACE fields until #287 lands them on Generation. */
export type AceXlBaseSongParams = Generation & {
  guidance_scale?: number;
  shift?: number;
  lm_cfg_scale?: number;
  use_cot_caption?: boolean;
};

export const FAMILY = "acestep-v15-xl-base";
export const PRECISIONS = ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"] as const;
export const FILES = [
  "acestep-v15-xl-base-BF16.gguf",
  "acestep-v15-xl-base-Q4_K_M.gguf",
  "acestep-v15-xl-base-Q5_K_M.gguf",
  "acestep-v15-xl-base-Q6_K.gguf",
  "acestep-v15-xl-base-Q8_0.gguf",
] as const;
export const WEIGHTS_REVISION = "666ac70204440867d8c01ba4b119cc79c95b370a";
export const ENGINE_SOURCE_REVISION = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";

export const IS_TURBO = false;
/** Catalog / GPU editor default. Pinned ace-server auto is 50 when steps are 0. */
export const DEFAULT_INFERENCE_STEPS = 80;
export const ENGINE_AUTO_STEPS = 50;
/** Official XL-BASE CFG. Must be sent; ace-server auto is 1.0 (CFG off). */
export const DEFAULT_GUIDANCE_SCALE = 7;
export const ENGINE_AUTO_GUIDANCE_SCALE = 1;
/** Official XL-BASE flow shift. Must be sent; ace-server auto is 1.0. */
export const DEFAULT_SHIFT = 3;
export const ENGINE_AUTO_SHIFT = 1;
export const DEFAULT_LM_TEMPERATURE = 0.85;
export const DEFAULT_LM_CFG_SCALE = 2;
export const DEFAULT_LM_TOP_P = 0.9;
export const DEFAULT_LM_TOP_K = 0;
export const DEFAULT_USE_COT_CAPTION = false;
export const ENGINE_DEFAULT_USE_COT_CAPTION = true;
export const UI_LM_TEMPERATURE_MIN = 0.3;
export const UI_LM_TEMPERATURE_MAX = 1.5;
export const MIN_DURATION = 10;
export const MAX_DURATION = 600;

export type Precision = (typeof PRECISIONS)[number];

export interface AceXlBaseRequested {
  inference_steps: number;
  guidance_scale?: number;
  shift?: number;
  lm_temperature?: number;
  lm_cfg_scale?: number;
  lm_top_p?: number;
  lm_top_k?: number;
  use_cot_caption?: boolean;
}

export interface AceXlBaseEffective {
  inference_steps: number;
  guidance_scale: number;
  shift: number;
  lm_temperature: number;
  lm_cfg_scale: number;
  lm_top_p: number;
  lm_top_k: number;
  use_cot_caption: boolean;
}

export interface AceXlBaseEditorValues extends AceXlBaseEffective {
  restoreModelDefaults: boolean;
}

export function matches(synthesis = ""): boolean {
  const name = synthesis.split(/[/\\]/).pop() ?? synthesis;
  return name.startsWith("acestep-v15-xl-base-") && name.endsWith(".gguf");
}

export function matchesSelection(selection?: ModelSelection | null): boolean {
  return selection?.provider === "ace-step" && matches(selection.synthesis);
}

export function precision(synthesis = ""): Precision | undefined {
  const name = (synthesis.split(/[/\\]/).pop() ?? synthesis)
    .replace(/^acestep-v15-xl-base-/, "")
    .replace(/\.gguf$/, "");
  return PRECISIONS.find(item => item === name);
}

export function lmApplies(taskType = "text2music"): boolean {
  return taskType !== "cover" && taskType !== "cover-nofsq" && taskType !== "repaint" && taskType !== "extract";
}

export function defaults(): AceXlBaseEffective {
  return {
    inference_steps: DEFAULT_INFERENCE_STEPS,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    shift: DEFAULT_SHIFT,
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

/** New-job / reset values. Zero steps become the catalog 80, not ace-server 50. */
export function effective(requested: AceXlBaseRequested = { inference_steps: 0 }): AceXlBaseEffective {
  const fallback = defaults();
  return {
    inference_steps: effectiveSteps(requested.inference_steps),
    guidance_scale: positive(requested.guidance_scale) ?? fallback.guidance_scale,
    shift: positive(requested.shift) ?? fallback.shift,
    lm_temperature: requested.lm_temperature ?? fallback.lm_temperature,
    lm_cfg_scale: positive(requested.lm_cfg_scale) ?? fallback.lm_cfg_scale,
    lm_top_p: positive(requested.lm_top_p) ?? fallback.lm_top_p,
    lm_top_k: requested.lm_top_k ?? fallback.lm_top_k,
    use_cot_caption: requested.use_cot_caption ?? fallback.use_cot_caption,
  };
}

/** Historical omitted fields used the pinned ace-server autos (50 / 1.0 / 1.0). */
export function restoreFromSong(params: AceXlBaseSongParams = {}): AceXlBaseEffective {
  const hasStoredSteps = params.inference_steps != null && params.inference_steps > 0;
  return {
    inference_steps: hasStoredSteps ? effectiveSteps(params.inference_steps) : ENGINE_AUTO_STEPS,
    guidance_scale: positive(params.guidance_scale) ?? ENGINE_AUTO_GUIDANCE_SCALE,
    shift: positive(params.shift) ?? ENGINE_AUTO_SHIFT,
    lm_temperature: params.lm_temperature ?? DEFAULT_LM_TEMPERATURE,
    lm_cfg_scale: positive(params.lm_cfg_scale) ?? DEFAULT_LM_CFG_SCALE,
    lm_top_p: DEFAULT_LM_TOP_P,
    lm_top_k: DEFAULT_LM_TOP_K,
    use_cot_caption: params.use_cot_caption ?? (params.keep_caption === undefined ? false : !params.keep_caption),
  };
}

export function validate(requested: AceXlBaseRequested): string | undefined {
  if (!Number.isInteger(requested.inference_steps) || requested.inference_steps < 0 || requested.inference_steps > MAX_INFERENCE_STEPS) {
    return "ace_xl_base_invalid_steps";
  }
  if (requested.guidance_scale != null && !(requested.guidance_scale >= 0 && requested.guidance_scale <= 20)) return "ace_xl_base_invalid_guidance";
  if (requested.shift != null && !(requested.shift >= 0 && requested.shift <= 10)) return "ace_xl_base_invalid_shift";
  if (requested.lm_temperature != null && !(requested.lm_temperature >= 0 && requested.lm_temperature <= 3)) return "ace_xl_base_invalid_lm_temperature";
  if (requested.lm_cfg_scale != null && !(requested.lm_cfg_scale >= 0 && requested.lm_cfg_scale <= 20)) return "ace_xl_base_invalid_lm_cfg";
  if (requested.lm_top_p != null && !(requested.lm_top_p > 0 && requested.lm_top_p <= 1)) return "ace_xl_base_invalid_lm_top_p";
  if (requested.lm_top_k != null && (!Number.isInteger(requested.lm_top_k) || requested.lm_top_k < 0)) return "ace_xl_base_invalid_lm_top_k";
}

export function requestFromEditor(values: AceXlBaseEditorValues): AceXlBaseSongParams {
  return {
    inference_steps: values.inference_steps,
    guidance_scale: values.guidance_scale,
    shift: values.shift,
    lm_temperature: values.lm_temperature,
    lm_cfg_scale: values.lm_cfg_scale,
    keep_caption: !values.use_cot_caption,
  };
}

export function compatibleOnModelChange(previous: AceXlBaseSongParams, nextSynthesis: string): AceXlBaseSongParams {
  if (!matches(nextSynthesis)) {
    const { guidance_scale: _guidance, shift: _shift, lm_cfg_scale: _cfg, ...rest } = previous;
    return rest;
  }
  const restored = restoreFromSong(previous);
  return { ...previous, ...requestFromEditor({ ...restored, restoreModelDefaults: false }) };
}

export function durationBounds(extended: boolean): { min: number; max: number } {
  return { min: MIN_DURATION, max: extended ? MAX_EXTENDED_DURATION : MAX_DURATION };
}

/** Editor → job → runner regression fixture: 120 steps instead of catalog 80. */
export const NON_DEFAULT_REGRESSION: AceXlBaseEditorValues = {
  inference_steps: 120,
  guidance_scale: 5,
  shift: 2,
  lm_temperature: 0.65,
  lm_cfg_scale: 3,
  lm_top_p: DEFAULT_LM_TOP_P,
  lm_top_k: DEFAULT_LM_TOP_K,
  use_cot_caption: false,
  restoreModelDefaults: false,
};
