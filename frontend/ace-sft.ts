import type { Generation, ModelSelection } from "./types";

export type AceSftExtras = {
  guidance_scale?: number;
  shift?: number;
  lm_cfg_scale?: number;
  lm_top_p?: number;
  lm_top_k?: number;
  solver?: string;
  stork_substeps?: number;
};

export type AceSftJobParams = Generation & AceSftExtras & {
  ace?: AceSftExtras;
  use_cot_caption?: boolean;
};

export const ACE_SFT_FAMILY = "acestep-v15-sft";
export const ACE_SFT_PRECISIONS = ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"] as const;
export const ACE_SFT_FILES = ACE_SFT_PRECISIONS.map(precision => `acestep-v15-sft-${precision}.gguf`);
export const ACE_SFT_ENGINE_AUTO_STEPS = 50;
export const ACE_SFT_CATALOG_STEPS = 80;
export const ACE_SFT_CPU_STEPS = 30;
export const ACE_SFT_MAX_STEPS = 200;
export const ACE_SFT_AUTO_GUIDANCE = 1;
export const ACE_SFT_AUTO_SHIFT = 1;
export const ACE_SFT_DEFAULT_LM_CFG = 2;
export const ACE_SFT_DEFAULT_LM_TOP_P = 0.9;
export const ACE_SFT_DEFAULT_TEMPERATURE = 0.85;
export const ACE_SFT_SOLVERS = ["euler", "sde", "dpm3m", "stork4"] as const;
export type AceSftSolver = (typeof ACE_SFT_SOLVERS)[number];

export interface AceSftControls {
  inference_steps: number;
  lm_temperature: number;
  guidance_scale: number;
  shift: number;
  lm_cfg_scale: number;
  lm_top_p: number;
  lm_top_k: number;
  solver: AceSftSolver;
  stork_substeps: number;
  use_cot_caption: boolean;
}

export function isAceSftSynthesis(file: string | undefined | null): boolean {
  const name = file?.split(/[/\\]/).pop() ?? "";
  return name.startsWith("acestep-v15-sft-") && name.endsWith(".gguf");
}

export function isAceSftSelection(selection: ModelSelection | null | undefined): boolean {
  return selection?.provider === "ace-step" && isAceSftSynthesis(selection.synthesis);
}

export function aceSftDefaults(backend: "gpu" | "cpu" | string = "gpu"): AceSftControls {
  return {
    inference_steps: backend === "cpu" ? ACE_SFT_CPU_STEPS : ACE_SFT_CATALOG_STEPS,
    lm_temperature: ACE_SFT_DEFAULT_TEMPERATURE,
    guidance_scale: ACE_SFT_AUTO_GUIDANCE,
    shift: ACE_SFT_AUTO_SHIFT,
    lm_cfg_scale: ACE_SFT_DEFAULT_LM_CFG,
    lm_top_p: ACE_SFT_DEFAULT_LM_TOP_P,
    lm_top_k: 0,
    solver: "euler",
    stork_substeps: 10,
    use_cot_caption: false,
  };
}

function number(value: unknown, fallback: number): number {
  return typeof value === "number" && Number.isFinite(value) ? value : fallback;
}

function merged(params: AceSftJobParams, field: keyof AceSftExtras): unknown {
  return params.ace?.[field] ?? params[field];
}

function engineSteps(value: unknown): number {
  const steps = number(value, 0);
  if (steps <= 0) return ACE_SFT_ENGINE_AUTO_STEPS;
  return Math.max(1, Math.min(ACE_SFT_MAX_STEPS, Math.trunc(steps)));
}

/** Historical runner autos for missing extras. Do not apply the current catalog 80. */
export function restoreAceSft(params: AceSftJobParams): AceSftControls {
  const solverValue = merged(params, "solver");
  const solver = ACE_SFT_SOLVERS.includes(solverValue as AceSftSolver) ? solverValue as AceSftSolver : "euler";
  const guidance = number(merged(params, "guidance_scale"), 0);
  const shift = number(merged(params, "shift"), 0);
  return {
    inference_steps: engineSteps(params.inference_steps),
    lm_temperature: number(params.lm_temperature, ACE_SFT_DEFAULT_TEMPERATURE),
    guidance_scale: guidance > 0 ? guidance : ACE_SFT_AUTO_GUIDANCE,
    shift: shift > 0 ? shift : ACE_SFT_AUTO_SHIFT,
    lm_cfg_scale: number(merged(params, "lm_cfg_scale"), 0) > 0 ? number(merged(params, "lm_cfg_scale"), ACE_SFT_DEFAULT_LM_CFG) : ACE_SFT_DEFAULT_LM_CFG,
    lm_top_p: number(merged(params, "lm_top_p"), 0) > 0 ? number(merged(params, "lm_top_p"), ACE_SFT_DEFAULT_LM_TOP_P) : ACE_SFT_DEFAULT_LM_TOP_P,
    lm_top_k: Math.max(0, Math.trunc(number(merged(params, "lm_top_k"), 0))),
    solver,
    stork_substeps: Math.max(1, Math.trunc(number(merged(params, "stork_substeps"), 10))),
    use_cot_caption: params.use_cot_caption === true || params.keep_caption === false,
  };
}

export function aceSftError(controls: AceSftControls): string | undefined {
  if (controls.inference_steps < 1 || controls.inference_steps > ACE_SFT_MAX_STEPS) {
    return "ace_sft_invalid_steps";
  }
  if (!(controls.lm_temperature >= 0 && controls.lm_temperature <= 3)) return "ace_sft_invalid_temperature";
  if (!(controls.guidance_scale >= 0 && controls.guidance_scale <= 10)) return "ace_sft_invalid_guidance";
  if (!(controls.shift >= 0 && controls.shift <= 10)) return "ace_sft_invalid_shift";
  if (!(controls.lm_cfg_scale >= 0 && controls.lm_cfg_scale <= 10)) return "ace_sft_invalid_lm_cfg";
  if (!(controls.lm_top_p > 0 && controls.lm_top_p <= 1)) return "ace_sft_invalid_top_p";
  if (controls.lm_top_k < 0) return "ace_sft_invalid_top_k";
  if (!ACE_SFT_SOLVERS.includes(controls.solver)) return "ace_sft_invalid_solver";
}

export function compatibleAceSft(previousSynthesis: string, previous: AceSftControls): AceSftControls {
  const next = { ...previous, inference_steps: Math.max(1, Math.min(ACE_SFT_MAX_STEPS, previous.inference_steps)) };
  if (previousSynthesis.includes("turbo")) {
    if (next.inference_steps <= 8) next.inference_steps = ACE_SFT_CATALOG_STEPS;
    if (next.shift === 3) next.shift = ACE_SFT_AUTO_SHIFT;
  }
  return next;
}

/** Effective values the job and runner should store. */
export function effectiveAceSft(controls: AceSftControls, inventsLyrics: boolean): AceSftControls {
  return {
    ...controls,
    inference_steps: engineSteps(controls.inference_steps),
    guidance_scale: controls.guidance_scale > 0 ? controls.guidance_scale : ACE_SFT_AUTO_GUIDANCE,
    shift: controls.shift > 0 ? controls.shift : ACE_SFT_AUTO_SHIFT,
    lm_temperature: inventsLyrics ? Math.min(controls.lm_temperature, ACE_SFT_DEFAULT_TEMPERATURE) : controls.lm_temperature,
  };
}

export function aceSftRequestPatch(controls: AceSftControls): Pick<Generation, "inference_steps" | "lm_temperature"> & Record<string, unknown> {
  const stored = effectiveAceSft(controls, false);
  const ace: AceSftExtras = {
    guidance_scale: stored.guidance_scale,
    shift: stored.shift,
    lm_cfg_scale: stored.lm_cfg_scale,
    lm_top_p: stored.lm_top_p,
    lm_top_k: stored.lm_top_k || undefined,
    solver: stored.solver,
    stork_substeps: stored.solver === "stork4" ? stored.stork_substeps : undefined,
  };
  return {
    inference_steps: stored.inference_steps,
    lm_temperature: stored.lm_temperature,
    keep_caption: !stored.use_cot_caption,
    ace,
    ...ace,
  };
}

const en = {
  extras: "ACE-Step SFT",
  guidance: "Guidance (CFG)",
  shift: "Flow shift",
  lm_cfg: "LM CFG",
  lm_top_p: "LM top-p",
  lm_top_k: "LM top-k",
  solver: "Sampler",
  stork: "Stork substeps",
  cot: "Let the language model rewrite the caption",
  reset: "Reset SFT defaults",
  ace_sft_invalid_steps: "ACE-Step SFT supports 1 to 200 diffusion steps.",
  ace_sft_invalid_temperature: "Language-model temperature must be between 0 and 3.",
  ace_sft_invalid_guidance: "Guidance must be automatic or between 0 and 10.",
  ace_sft_invalid_shift: "Flow shift must be automatic or between 0 and 10.",
  ace_sft_invalid_lm_cfg: "Language-model CFG must be between 0 and 10.",
  ace_sft_invalid_top_p: "Language-model top-p must be greater than 0 and at most 1.",
  ace_sft_invalid_top_k: "Language-model top-k must be 0 (off) or a positive integer.",
  ace_sft_invalid_solver: "Choose euler, sde, dpm3m or stork4.",
};

const de: typeof en = {
  extras: "ACE-Step SFT",
  guidance: "Guidance (CFG)",
  shift: "Flow-Shift",
  lm_cfg: "LM-CFG",
  lm_top_p: "LM Top-p",
  lm_top_k: "LM Top-k",
  solver: "Sampler",
  stork: "Stork-Unterschritte",
  cot: "Caption durch das Sprachmodell umschreiben lassen",
  reset: "SFT-Standardwerte wiederherstellen",
  ace_sft_invalid_steps: "ACE-Step SFT unterstützt 1 bis 200 Diffusionsschritte.",
  ace_sft_invalid_temperature: "Die Sprachmodell-Temperatur muss zwischen 0 und 3 liegen.",
  ace_sft_invalid_guidance: "Guidance muss automatisch oder zwischen 0 und 10 liegen.",
  ace_sft_invalid_shift: "Der Flow-Shift muss automatisch oder zwischen 0 und 10 liegen.",
  ace_sft_invalid_lm_cfg: "Die Sprachmodell-CFG muss zwischen 0 und 10 liegen.",
  ace_sft_invalid_top_p: "LM Top-p muss größer als 0 und höchstens 1 sein.",
  ace_sft_invalid_top_k: "LM Top-k muss 0 (aus) oder eine positive ganze Zahl sein.",
  ace_sft_invalid_solver: "Wähle euler, sde, dpm3m oder stork4.",
};

export function aceSftText(language: string): typeof en {
  return language.startsWith("de") ? de : en;
}
