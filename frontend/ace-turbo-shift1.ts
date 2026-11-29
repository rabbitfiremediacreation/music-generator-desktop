import {
  ACE_MAX_INFERENCE_STEPS,
  aceField,
  type AceOptions,
  type AceParameter,
  type AceProfile,
} from "./ace-parameters";
import { MAX_EXTENDED_DURATION, MAX_INFERENCE_STEPS } from "./generation-limits";
import type { Generation, ModelSelection } from "./types";

/** Extra ACE fields until #287 lands them on Generation. Nested `ace` is the shared envelope. */
export type AceTurboShift1SongParams = Generation & {
  guidance_scale?: number;
  shift?: number;
  lm_cfg_scale?: number;
  use_cot_caption?: boolean;
  ace?: AceOptions;
};

/** Catalog family. Generic turbo is #271; TURBO-SHIFT3 is #274. */
export const FAMILY = "acestep-v15-turbo-shift1";
export const PRECISIONS = ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"] as const;
export const FILES = [
  "acestep-v15-turbo-shift1-BF16.gguf",
  "acestep-v15-turbo-shift1-Q4_K_M.gguf",
  "acestep-v15-turbo-shift1-Q5_K_M.gguf",
  "acestep-v15-turbo-shift1-Q6_K.gguf",
  "acestep-v15-turbo-shift1-Q8_0.gguf",
] as const;
export const WEIGHTS_REVISION = "666ac70204440867d8c01ba4b119cc79c95b370a";
export const ENGINE_SOURCE_REVISION = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";
export const ENGINE_LABEL = "b7ba6d9-sandbox2-steps200";

export const IS_TURBO = true;
export const DEFAULT_INFERENCE_STEPS = 8;
export const DEFAULT_GUIDANCE_SCALE = 1;
/** Training / Studio default. Must be posted; runner auto for turbo is 3. */
export const DEFAULT_SHIFT = 1;
/** Pinned ace-server `ops_resolve_params` when `shift` is omitted on `is_turbo`. */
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
export const OPTIONAL_LM_FAMILIES = ["acestep-5Hz-lm-0.6B", "acestep-5Hz-lm-1.7B", "acestep-5Hz-lm-4B"];

export type Precision = (typeof PRECISIONS)[number];

export interface AceTurboShift1Requested {
  inference_steps: number;
  guidance_scale?: number;
  shift?: number;
  lm_temperature?: number;
  lm_cfg_scale?: number;
  lm_top_p?: number;
  lm_top_k?: number;
  use_cot_caption?: boolean;
}

export interface AceTurboShift1Effective {
  inference_steps: number;
  guidance_scale: number;
  shift: number;
  lm_temperature: number;
  lm_cfg_scale: number;
  lm_top_p: number;
  lm_top_k: number;
  use_cot_caption: boolean;
}

export interface AceTurboShift1EditorValues extends AceTurboShift1Effective {
  restoreModelDefaults: boolean;
}

const SHIFT1_PARAMETERS: AceParameter[] = [
  {
    id: "inference_steps",
    kind: "integer",
    units: "DiT steps",
    min: 1,
    max: ACE_MAX_INFERENCE_STEPS,
    default: DEFAULT_INFERENCE_STEPS,
    runnerAuto: DEFAULT_INFERENCE_STEPS,
    ui: "advanced",
    runnerField: "inference_steps",
    dependsOn: ["custom_timesteps"],
  },
  {
    id: "guidance_scale",
    kind: "float",
    units: "CFG",
    min: 0,
    max: 20,
    default: DEFAULT_GUIDANCE_SCALE,
    runnerAuto: 0,
    ui: "advanced",
    runnerField: "guidance_scale",
    dependsOn: [],
  },
  {
    id: "shift",
    kind: "float",
    units: "flow-matching shift",
    min: 0,
    max: 5,
    default: DEFAULT_SHIFT,
    runnerAuto: ENGINE_AUTO_SHIFT,
    ui: "advanced",
    runnerField: "shift",
    dependsOn: ["custom_timesteps"],
  },
  {
    id: "lm_temperature",
    kind: "float",
    units: "temperature",
    min: UI_LM_TEMPERATURE_MIN,
    max: UI_LM_TEMPERATURE_MAX,
    default: DEFAULT_LM_TEMPERATURE,
    runnerAuto: DEFAULT_LM_TEMPERATURE,
    ui: "advanced",
    runnerField: "lm_temperature",
    dependsOn: [],
  },
  {
    id: "lm_cfg_scale",
    kind: "float",
    units: "LM CFG",
    min: 0,
    max: 20,
    default: DEFAULT_LM_CFG_SCALE,
    runnerAuto: DEFAULT_LM_CFG_SCALE,
    ui: "advanced",
    runnerField: "lm_cfg_scale",
    dependsOn: [],
  },
  {
    id: "use_cot_caption",
    kind: "boolean",
    units: "",
    default: false,
    runnerAuto: true,
    ui: "direct",
    runnerField: "use_cot_caption",
    dependsOn: [],
  },
];

export const ACE_TURBO_SHIFT1_PROFILE: AceProfile = {
  family: FAMILY,
  turbo: true,
  engineAutoSteps: DEFAULT_INFERENCE_STEPS,
  catalogRecommendedSteps: DEFAULT_INFERENCE_STEPS,
  engineAutoShift: ENGINE_AUTO_SHIFT,
  engineAutoGuidance: DEFAULT_GUIDANCE_SCALE,
  precisions: [...PRECISIONS],
  optionalLmFamilies: [...OPTIONAL_LM_FAMILIES],
  lmRequiredForText2music: true,
  parameters: SHIFT1_PARAMETERS,
};

export function aceTurboShift1Parameter(id: string): AceParameter | undefined {
  return ACE_TURBO_SHIFT1_PROFILE.parameters.find(parameter => parameter.id === id);
}

export function matches(synthesis = ""): boolean {
  const name = synthesis.split(/[/\\]/).pop() ?? synthesis;
  return name.startsWith("acestep-v15-turbo-shift1-") && name.endsWith(".gguf");
}

export function matchesSelection(selection?: ModelSelection | null): boolean {
  return selection?.provider === "ace-step" && matches(selection.synthesis);
}

export function precision(synthesis = ""): Precision | undefined {
  const name = (synthesis.split(/[/\\]/).pop() ?? synthesis)
    .replace(/^acestep-v15-turbo-shift1-/, "")
    .replace(/\.gguf$/, "");
  return PRECISIONS.find(item => item === name);
}

export function lmApplies(taskType = "text2music"): boolean {
  return taskType !== "cover" && taskType !== "cover-nofsq" && taskType !== "lego";
}

export function defaults(): AceTurboShift1Effective {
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

function numberField(params: AceTurboShift1SongParams, key: keyof AceOptions | "lm_temperature"): number | undefined {
  const value = key === "lm_temperature" ? params.lm_temperature : aceField(params, key);
  return typeof value === "number" && Number.isFinite(value) ? value : undefined;
}

export function effective(requested: AceTurboShift1Requested = { inference_steps: 0 }): AceTurboShift1Effective {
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

export function validate(requested: AceTurboShift1Requested): string | undefined {
  if (!Number.isInteger(requested.inference_steps) || requested.inference_steps < 0 || requested.inference_steps > MAX_INFERENCE_STEPS) {
    return "ace_turbo_shift1_invalid_steps";
  }
  if (requested.guidance_scale != null && !(requested.guidance_scale >= 0 && requested.guidance_scale <= 15)) return "ace_turbo_shift1_invalid_guidance";
  if (requested.shift != null && !(requested.shift >= 0 && requested.shift <= 5)) return "ace_turbo_shift1_invalid_shift";
  if (requested.lm_temperature != null && !(requested.lm_temperature >= 0 && requested.lm_temperature <= 3)) return "ace_turbo_shift1_invalid_lm_temperature";
  if (requested.lm_cfg_scale != null && !(requested.lm_cfg_scale >= 0 && requested.lm_cfg_scale <= 10)) return "ace_turbo_shift1_invalid_lm_cfg";
  if (requested.lm_top_p != null && !(requested.lm_top_p > 0 && requested.lm_top_p <= 1)) return "ace_turbo_shift1_invalid_lm_top_p";
  if (requested.lm_top_k != null && (!Number.isInteger(requested.lm_top_k) || requested.lm_top_k < 0)) return "ace_turbo_shift1_invalid_lm_top_k";
}

/** Repeat of an old job: omitted shift actually ran as turbo auto 3.0. Nested `ace` wins. */
export function restoreShift(params: AceTurboShift1SongParams = {}): number {
  return positive(numberField(params, "shift")) ?? ENGINE_AUTO_SHIFT;
}

/** Restore a stored job. Missing steps use the turbo 8-step default; missing shift uses historical auto 3.0. */
export function restoreFromSong(params: AceTurboShift1SongParams = {}): AceTurboShift1Effective {
  const shift = numberField(params, "shift");
  const resolved = effective({
    inference_steps: params.inference_steps ?? 0,
    guidance_scale: numberField(params, "guidance_scale") ?? params.cfg_scale,
    shift,
    lm_temperature: numberField(params, "lm_temperature"),
    lm_cfg_scale: numberField(params, "lm_cfg_scale"),
    use_cot_caption: params.use_cot_caption ?? (params.keep_caption === undefined ? undefined : !params.keep_caption),
  });
  if (shift == null) resolved.shift = ENGINE_AUTO_SHIFT;
  return resolved;
}

/** Extra generation fields this family adds on top of the shared ACE editor. */
export function requestFromEditor(values: AceTurboShift1EditorValues): AceTurboShift1SongParams {
  return {
    inference_steps: values.inference_steps,
    guidance_scale: values.guidance_scale,
    shift: values.shift,
    lm_temperature: values.lm_temperature,
    lm_cfg_scale: values.lm_cfg_scale,
    keep_caption: !values.use_cot_caption,
  };
}

export function compatibleOnModelChange(previous: AceTurboShift1SongParams, nextSynthesis: string): AceTurboShift1SongParams {
  if (!matches(nextSynthesis)) {
    const { guidance_scale: _guidance, shift: _shift, lm_cfg_scale: _cfg, ace, ...rest } = previous;
    if (!ace) return rest;
    const { guidance_scale: _nestedGuidance, shift: _nestedShift, lm_cfg_scale: _nestedCfg, ...aceRest } = ace;
    return Object.keys(aceRest).length ? { ...rest, ace: aceRest } : rest;
  }
  const restored = restoreFromSong(previous);
  return { ...previous, ...requestFromEditor({ ...restored, restoreModelDefaults: false }) };
}

export function durationBounds(extended: boolean): { min: number; max: number } {
  return { min: MIN_DURATION, max: extended ? MAX_EXTENDED_DURATION : MAX_DURATION };
}

/** Editor → job → runner regression fixture: 12 steps instead of turbo's 8, with shift 1 posted. */
export const NON_DEFAULT_REGRESSION: AceTurboShift1EditorValues = {
  inference_steps: 12,
  guidance_scale: 1.5,
  shift: DEFAULT_SHIFT,
  lm_temperature: 0.65,
  lm_cfg_scale: 2.5,
  lm_top_p: DEFAULT_LM_TOP_P,
  lm_top_k: DEFAULT_LM_TOP_K,
  use_cot_caption: false,
  restoreModelDefaults: false,
};
