import { MAX_EXTENDED_DURATION, MAX_INFERENCE_STEPS } from "./generation-limits";
import type { Generation, ModelSelection } from "./types";

/** Extra ACE fields until #287 lands them on Generation. */
export type AceXlSftSongParams = Generation & {
  guidance_scale?: number;
  shift?: number;
  lm_cfg_scale?: number;
  lm_top_p?: number;
  lm_top_k?: number;
  use_cot_caption?: boolean;
  lm_mode?: "generate" | "inspire" | "format";
  ace?: {
    guidance_scale?: number;
    shift?: number;
    lm_cfg_scale?: number;
    lm_top_p?: number;
    lm_top_k?: number;
  };
  cfg_scale?: number;
};

/** Catalog family. Standard SFT is #269; XL-SFTTURBO50 is #277. */
export const FAMILY = "acestep-v15-xl-sft";
export const PRECISIONS = ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"] as const;
export const FILES = [
  "acestep-v15-xl-sft-BF16.gguf",
  "acestep-v15-xl-sft-Q4_K_M.gguf",
  "acestep-v15-xl-sft-Q5_K_M.gguf",
  "acestep-v15-xl-sft-Q6_K.gguf",
  "acestep-v15-xl-sft-Q8_0.gguf",
] as const;
export const WEIGHTS_REVISION = "666ac70204440867d8c01ba4b119cc79c95b370a";
export const ENGINE_SOURCE_REVISION = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";
export const ENGINE_LABEL = "b7ba6d9-sandbox2-steps200";

export const IS_TURBO = false;
export const ENGINE_AUTO_STEPS = 50;
export const CATALOG_RECOMMENDED_STEPS = 80;
export const CPU_RECOMMENDED_STEPS = 30;
export const DEFAULT_GUIDANCE_SCALE = 1;
export const DEFAULT_SHIFT = 1;
export const DEFAULT_LM_TEMPERATURE = 0.85;
export const DEFAULT_LM_CFG_SCALE = 2;
export const DEFAULT_LM_TOP_P = 0.9;
export const DEFAULT_LM_TOP_K = 0;
export const DEFAULT_USE_COT_CAPTION = false;
export const DEFAULT_LM_MODE = "generate";
export const MIN_DURATION = 10;
export const MAX_DURATION = 600;

export type Precision = (typeof PRECISIONS)[number];

export interface AceXlSftRequested {
  inference_steps: number;
  guidance_scale?: number;
  shift?: number;
  lm_temperature?: number;
  lm_cfg_scale?: number;
  lm_top_p?: number;
  lm_top_k?: number;
  use_cot_caption?: boolean;
  lm_mode?: AceXlSftSongParams["lm_mode"];
}

export interface AceXlSftEffective {
  inference_steps: number;
  guidance_scale: number;
  shift: number;
  lm_temperature: number;
  lm_cfg_scale: number;
  lm_top_p: number;
  lm_top_k: number;
  use_cot_caption: boolean;
  lm_mode: NonNullable<AceXlSftSongParams["lm_mode"]>;
}

export interface AceXlSftEditorValues extends AceXlSftEffective {
  restoreModelDefaults: boolean;
}

export function matches(synthesis = ""): boolean {
  const name = synthesis.split(/[/\\]/).pop() ?? synthesis;
  return name.startsWith("acestep-v15-xl-sft-") && name.endsWith(".gguf");
}

export function matchesSelection(selection?: ModelSelection | null): boolean {
  return selection?.provider === "ace-step" && matches(selection.synthesis);
}

export function precision(synthesis = ""): Precision | undefined {
  const name = (synthesis.split(/[/\\]/).pop() ?? synthesis)
    .replace(/^acestep-v15-xl-sft-/, "")
    .replace(/\.gguf$/, "");
  return PRECISIONS.find(item => item === name);
}

export function lmApplies(taskType = "text2music"): boolean {
  return taskType !== "cover" && taskType !== "cover-nofsq" && taskType !== "lego";
}

export function recommendedSteps(backend: string): number {
  return backend.toLowerCase() === "cpu" ? CPU_RECOMMENDED_STEPS : CATALOG_RECOMMENDED_STEPS;
}

export function defaults(): AceXlSftEffective {
  return {
    inference_steps: CATALOG_RECOMMENDED_STEPS,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    shift: DEFAULT_SHIFT,
    lm_temperature: DEFAULT_LM_TEMPERATURE,
    lm_cfg_scale: DEFAULT_LM_CFG_SCALE,
    lm_top_p: DEFAULT_LM_TOP_P,
    lm_top_k: DEFAULT_LM_TOP_K,
    use_cot_caption: DEFAULT_USE_COT_CAPTION,
    lm_mode: DEFAULT_LM_MODE,
  };
}

export function effectiveSteps(steps?: number | null): number {
  if (steps == null || steps === 0 || !Number.isFinite(steps)) return ENGINE_AUTO_STEPS;
  return Math.max(1, Math.min(MAX_INFERENCE_STEPS, Math.trunc(steps)));
}

function positive(value?: number | null): number | undefined {
  return value != null && Number.isFinite(value) && value > 0 ? value : undefined;
}

export function effective(requested: AceXlSftRequested = { inference_steps: 0 }): AceXlSftEffective {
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
    lm_mode: requested.lm_mode ?? fallback.lm_mode,
  };
}

export function validate(requested: AceXlSftRequested): string | undefined {
  if (!Number.isInteger(requested.inference_steps) || requested.inference_steps < 0 || requested.inference_steps > MAX_INFERENCE_STEPS) {
    return "ace_xl_sft_invalid_steps";
  }
  if (requested.guidance_scale != null && !(requested.guidance_scale >= 0 && requested.guidance_scale <= 10)) return "ace_xl_sft_invalid_guidance";
  if (requested.shift != null && !(requested.shift >= 0 && requested.shift <= 10)) return "ace_xl_sft_invalid_shift";
  if (requested.lm_temperature != null && !(requested.lm_temperature >= 0 && requested.lm_temperature <= 3)) return "ace_xl_sft_invalid_lm_temperature";
  if (requested.lm_cfg_scale != null && !(requested.lm_cfg_scale >= 0 && requested.lm_cfg_scale <= 10)) return "ace_xl_sft_invalid_lm_cfg";
  if (requested.lm_top_p != null && !(requested.lm_top_p > 0 && requested.lm_top_p <= 1)) return "ace_xl_sft_invalid_lm_top_p";
  if (requested.lm_top_k != null && (!Number.isInteger(requested.lm_top_k) || requested.lm_top_k < 0)) return "ace_xl_sft_invalid_lm_top_k";
}

function field(params: AceXlSftSongParams, key: "guidance_scale" | "shift" | "lm_cfg_scale" | "lm_top_p" | "lm_top_k"): number | undefined {
  const flat = params[key];
  if (typeof flat === "number") return flat;
  const nested = params.ace?.[key];
  if (typeof nested === "number") return nested;
  if (key === "guidance_scale" && typeof params.cfg_scale === "number") return params.cfg_scale;
}

/** Restore a stored job. Missing/zero fields keep the defaults that were in force then. */
export function restoreFromSong(params: AceXlSftSongParams = {}): AceXlSftEffective {
  return effective({
    inference_steps: params.inference_steps ?? 0,
    guidance_scale: field(params, "guidance_scale"),
    shift: field(params, "shift"),
    lm_temperature: params.lm_temperature,
    lm_cfg_scale: field(params, "lm_cfg_scale"),
    lm_top_p: field(params, "lm_top_p"),
    lm_top_k: field(params, "lm_top_k"),
    use_cot_caption: params.use_cot_caption ?? (params.keep_caption === undefined ? undefined : !params.keep_caption),
    lm_mode: params.lm_mode,
  });
}

/** Extra generation fields this family adds on top of the shared ACE editor. */
export function requestFromEditor(values: AceXlSftEditorValues): AceXlSftSongParams {
  return {
    inference_steps: values.inference_steps,
    guidance_scale: values.guidance_scale,
    shift: values.shift,
    lm_temperature: values.lm_temperature,
    lm_cfg_scale: values.lm_cfg_scale,
    keep_caption: !values.use_cot_caption,
    use_cot_caption: values.use_cot_caption,
  };
}

export function compatibleOnModelChange(previous: AceXlSftSongParams, nextSynthesis: string): AceXlSftSongParams {
  if (!matches(nextSynthesis)) {
    const { guidance_scale: _guidance, shift: _shift, lm_cfg_scale: _cfg, ace: _ace, ...rest } = previous;
    return rest;
  }
  const restored = restoreFromSong(previous);
  const fromTurbo = (previous.model_selection?.synthesis ?? "").includes("turbo");
  const next = fromTurbo && restored.inference_steps <= 8
    ? { ...restored, inference_steps: CATALOG_RECOMMENDED_STEPS, shift: restored.shift === 3 ? DEFAULT_SHIFT : restored.shift }
    : restored;
  return { ...previous, ...requestFromEditor({ ...next, restoreModelDefaults: false }) };
}

export function durationBounds(extended: boolean): { min: number; max: number } {
  return { min: MIN_DURATION, max: extended ? MAX_EXTENDED_DURATION : MAX_DURATION };
}

/** Editor → job → runner regression: catalog 80 steps, CFG 1.8, shift 2.5, LM CoT on. */
export const NON_DEFAULT_REGRESSION: AceXlSftEditorValues = {
  inference_steps: 80,
  guidance_scale: 1.8,
  shift: 2.5,
  lm_temperature: 0.65,
  lm_cfg_scale: 3,
  lm_top_p: DEFAULT_LM_TOP_P,
  lm_top_k: DEFAULT_LM_TOP_K,
  use_cot_caption: true,
  lm_mode: DEFAULT_LM_MODE,
  restoreModelDefaults: false,
};
