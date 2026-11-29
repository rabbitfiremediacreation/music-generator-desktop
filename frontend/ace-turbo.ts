import { MAX_INFERENCE_STEPS } from "./generation-limits";

export const ACE_TURBO_FAMILY = "acestep-v15-turbo";
export const ACE_TURBO_PRECISIONS = ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"] as const;
export const ACE_TURBO_DEFAULT_STEPS = 8;
export const ACE_TURBO_DEFAULT_GUIDANCE = 1;
export const ACE_TURBO_DEFAULT_SHIFT = 3;
export const ACE_TURBO_DEFAULT_LM_CFG = 2;
export const ACE_TURBO_DEFAULT_LM_TOP_P = 0.9;
export const ACE_TURBO_DEFAULT_LM_TOP_K = 0;
export const ACE_TURBO_DEFAULT_SOLVER = "euler";
export const ACE_TURBO_DEFAULT_LM_MODE = "generate";
export const ACE_TURBO_SOLVERS = ["euler", "sde", "dpm3m", "stork4"] as const;
export const ACE_TURBO_DCW_MODES = ["low", "high", "double", "pix"] as const;

export type AceTurboSolver = (typeof ACE_TURBO_SOLVERS)[number];
export type AceTurboDcwMode = (typeof ACE_TURBO_DCW_MODES)[number];

export interface AceTurboOptions {
  guidance_scale?: number;
  shift?: number;
  lm_cfg_scale?: number;
  lm_top_p?: number;
  lm_top_k?: number;
  lm_negative_prompt?: string;
  lm_mode?: "generate";
  solver?: AceTurboSolver;
  stork_substeps?: number;
  dcw_scaler?: number;
  dcw_high_scaler?: number;
  dcw_mode?: AceTurboDcwMode;
  custom_timesteps?: string;
  use_cot_caption?: boolean;
}

export function isAceTurboSelection(selection?: { provider?: string; synthesis?: string; language?: string } | null): boolean {
  return selection?.provider === "ace-step" && isAceTurboSynthesis(selection.synthesis);
}

export function isAceTurboSynthesis(file?: string | null): boolean {
  const name = file?.split(/[\\/]/).pop()?.replace(/\.gguf$/i, "") ?? "";
  return ACE_TURBO_PRECISIONS.some(precision => name.toLowerCase() === `${ACE_TURBO_FAMILY}-${precision}`.toLowerCase());
}

export function aceTurboDefaults(): Required<Pick<AceTurboOptions, "guidance_scale" | "shift" | "lm_cfg_scale" | "lm_top_p" | "lm_top_k" | "solver" | "lm_mode" | "use_cot_caption">> {
  return {
    guidance_scale: ACE_TURBO_DEFAULT_GUIDANCE,
    shift: ACE_TURBO_DEFAULT_SHIFT,
    lm_cfg_scale: ACE_TURBO_DEFAULT_LM_CFG,
    lm_top_p: ACE_TURBO_DEFAULT_LM_TOP_P,
    lm_top_k: ACE_TURBO_DEFAULT_LM_TOP_K,
    solver: ACE_TURBO_DEFAULT_SOLVER,
    lm_mode: ACE_TURBO_DEFAULT_LM_MODE,
    use_cot_caption: false,
  };
}

export function aceTurboFromParams(params: {
  ace_turbo?: AceTurboOptions;
  ace?: AceTurboOptions;
  guidance_scale?: number;
  cfg_scale?: number;
  shift?: number;
  lm_cfg_scale?: number;
  lm_top_p?: number;
  lm_top_k?: number;
  lm_negative_prompt?: string;
  lm_mode?: string;
  solver?: string;
  stork_substeps?: number;
  dcw_scaler?: number;
  dcw_high_scaler?: number;
  dcw_mode?: string;
  custom_timesteps?: string;
  use_cot_caption?: boolean;
} | undefined): AceTurboOptions {
  const nested = params?.ace_turbo ?? params?.ace ?? {};
  const options: AceTurboOptions = {};
  const guidance = nested.guidance_scale ?? params?.guidance_scale ?? params?.cfg_scale;
  const shift = nested.shift ?? params?.shift;
  const lmCfg = nested.lm_cfg_scale ?? params?.lm_cfg_scale;
  const topP = nested.lm_top_p ?? params?.lm_top_p;
  const topK = nested.lm_top_k ?? params?.lm_top_k;
  const negative = nested.lm_negative_prompt ?? params?.lm_negative_prompt;
  const mode = nested.lm_mode ?? (params?.lm_mode === "generate" ? "generate" : undefined);
  const solver = nested.solver ?? (ACE_TURBO_SOLVERS.includes(params?.solver as AceTurboSolver) ? params?.solver as AceTurboSolver : undefined);
  const stork = nested.stork_substeps ?? params?.stork_substeps;
  const dcw = nested.dcw_scaler ?? params?.dcw_scaler;
  const dcwHigh = nested.dcw_high_scaler ?? params?.dcw_high_scaler;
  const dcwMode = nested.dcw_mode ?? (ACE_TURBO_DCW_MODES.includes(params?.dcw_mode as AceTurboDcwMode) ? params?.dcw_mode as AceTurboDcwMode : undefined);
  const timesteps = nested.custom_timesteps ?? params?.custom_timesteps;
  const cot = nested.use_cot_caption ?? params?.use_cot_caption;
  if (guidance !== undefined) options.guidance_scale = guidance;
  if (shift !== undefined) options.shift = shift;
  if (lmCfg !== undefined) options.lm_cfg_scale = lmCfg;
  if (topP !== undefined) options.lm_top_p = topP;
  if (topK !== undefined) options.lm_top_k = topK;
  if (negative) options.lm_negative_prompt = negative;
  if (mode) options.lm_mode = mode;
  if (solver) options.solver = solver;
  if (stork !== undefined) options.stork_substeps = stork;
  if (dcw !== undefined) options.dcw_scaler = dcw;
  if (dcwHigh !== undefined) options.dcw_high_scaler = dcwHigh;
  if (dcwMode) options.dcw_mode = dcwMode;
  if (timesteps) options.custom_timesteps = timesteps;
  if (cot) options.use_cot_caption = cot;
  return options;
}

export type AceTurboError =
  | "ace_turbo_invalid_options"
  | "ace_turbo_invalid_negative_prompt"
  | "ace_turbo_lm_mode_requires_generate"
  | "ace_turbo_invalid_solver"
  | "ace_turbo_stork_requires_stork4"
  | "ace_turbo_invalid_dcw_mode"
  | "ace_turbo_high_scaler_requires_double"
  | "ace_turbo_invalid_custom_timesteps"
  | "ace_turbo_lm_controls_require_language_model"
  | "ace_turbo_invalid_steps";

export function aceTurboOptionsError(options: AceTurboOptions, hasLm: boolean, inferenceSteps?: number): AceTurboError | undefined {
  if (inferenceSteps !== undefined && (!Number.isInteger(inferenceSteps) || inferenceSteps < 1 || inferenceSteps > MAX_INFERENCE_STEPS)) {
    return "ace_turbo_invalid_steps";
  }
  if (invalidRange(options.guidance_scale, 20) || invalidRange(options.shift, 10)
    || (options.lm_cfg_scale !== undefined && (!Number.isFinite(options.lm_cfg_scale) || options.lm_cfg_scale < 0))
    || (options.lm_top_p !== undefined && (!Number.isFinite(options.lm_top_p) || options.lm_top_p <= 0 || options.lm_top_p > 1))
    || (options.lm_top_k !== undefined && (!Number.isInteger(options.lm_top_k) || options.lm_top_k < 0))
    || (options.dcw_scaler !== undefined && (!Number.isFinite(options.dcw_scaler) || options.dcw_scaler < 0))
    || (options.dcw_high_scaler !== undefined && (!Number.isFinite(options.dcw_high_scaler) || options.dcw_high_scaler < 0))
    || options.stork_substeps === 0) {
    return "ace_turbo_invalid_options";
  }
  if (options.lm_negative_prompt && (new TextEncoder().encode(options.lm_negative_prompt).length > 8 * 1024 || options.lm_negative_prompt.includes("\0"))) {
    return "ace_turbo_invalid_negative_prompt";
  }
  if (options.lm_mode && options.lm_mode !== "generate") return "ace_turbo_lm_mode_requires_generate";
  if (options.solver && !ACE_TURBO_SOLVERS.includes(options.solver)) return "ace_turbo_invalid_solver";
  if (options.stork_substeps !== undefined && (options.solver ?? ACE_TURBO_DEFAULT_SOLVER) !== "stork4") return "ace_turbo_stork_requires_stork4";
  if (options.dcw_mode && !ACE_TURBO_DCW_MODES.includes(options.dcw_mode)) return "ace_turbo_invalid_dcw_mode";
  if (options.dcw_high_scaler !== undefined && (options.dcw_mode ?? "low") !== "double") return "ace_turbo_high_scaler_requires_double";
  if (options.custom_timesteps !== undefined) {
    const steps = options.custom_timesteps.split(",").map(part => Number(part.trim()));
    if (steps.length < 2 || steps.some(value => !Number.isFinite(value))) return "ace_turbo_invalid_custom_timesteps";
  }
  if (!hasLm && (options.lm_cfg_scale !== undefined || options.lm_top_p !== undefined || options.lm_top_k !== undefined
    || options.lm_negative_prompt || options.lm_mode)) {
    return "ace_turbo_lm_controls_require_language_model";
  }
}

function invalidRange(value: number | undefined, max: number): boolean {
  return value !== undefined && (!Number.isFinite(value) || value < 0 || value > max);
}

export function aceTurboRunnerValues(options: AceTurboOptions, inferenceSteps = 0): Record<string, unknown> {
  const defaults = aceTurboDefaults();
  return {
    inference_steps: inferenceSteps === 0 ? ACE_TURBO_DEFAULT_STEPS : Math.min(MAX_INFERENCE_STEPS, inferenceSteps),
    guidance_scale: options.guidance_scale ?? defaults.guidance_scale,
    shift: options.shift ?? defaults.shift,
    lm_cfg_scale: options.lm_cfg_scale ?? defaults.lm_cfg_scale,
    lm_top_p: options.lm_top_p ?? defaults.lm_top_p,
    lm_top_k: options.lm_top_k ?? defaults.lm_top_k,
    lm_mode: options.lm_mode ?? defaults.lm_mode,
    solver: options.solver ?? defaults.solver,
    use_cot_caption: options.use_cot_caption ?? false,
  };
}
