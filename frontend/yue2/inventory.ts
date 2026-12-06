import type { Yue2Options, Yue2Sampling } from "../types";
import { MAX_INFERENCE_STEPS } from "../generation-limits";

export const YUE2_PINNED_REVISION = "e646d5228911ae1b81ac2a261115a255848ce85f";
export const YUE2_PINNED_GGML_REVISION = "ef4555b7aede4467a5de803b103615e0a5f30dd8";
export const YUE2_PRECISIONS = ["Q8_0", "Q6_K", "Q5_K_M", "BF16"] as const;
export const YUE2_DEFAULT_STEPS = 32;
export const YUE2_ENGINE_PEAK_CLIP = 10;
export const YUE2_APP_PEAK_CLIP = 0;
export const YUE2_ENGINE_CFG_SCALE = -1;
export const YUE2_MAX_SCORE_BYTES = 16 * 1024;

export const YUE2_ABC_SAMPLING = {
  temperature: 0.7,
  top_p: 0.9,
  top_k: 30,
  repetition_penalty: 1.005,
  penalty_window: 100,
  min_tokens: 32,
  max_tokens: 4096,
} as const satisfies Required<Yue2Sampling>;

export const YUE2_SEMANTIC_SAMPLING = {
  temperature: 1,
  top_p: 0.95,
  top_k: 100,
  repetition_penalty: 1.2,
  penalty_window: 50,
  min_tokens: 200,
  max_tokens: 9000,
} as const satisfies Required<Yue2Sampling>;

export const YUE2_SAMPLING_DEFAULTS = {
  abc_sampling: YUE2_ABC_SAMPLING,
  semantic_sampling: YUE2_SEMANTIC_SAMPLING,
} as const;

export type Yue2SamplingStage = keyof typeof YUE2_SAMPLING_DEFAULTS;

export const YUE2_SAMPLING_STAGES = Object.keys(YUE2_SAMPLING_DEFAULTS) as Yue2SamplingStage[];

/** Restore a stored score, or the score the last run actually sent to yue-synth. */
export function reusedYue2Options(
  stored: Yue2Options | undefined,
  resultMeta?: { abc?: unknown } | null,
): Yue2Options {
  const options = { ...stored };
  if (!options.abc?.trim() && typeof resultMeta?.abc === "string" && resultMeta.abc.trim()) {
    options.abc = resultMeta.abc;
  }
  return options;
}

export const YUE2_CONTROLS = [
  { field: "cot", type: "enum", units: "", bounds: "full | melody | off", engineDefault: "full", appDefault: "omit → full", stage: "planning", ui: "YuE2 settings", runner: "cot", dependsOn: "off forbids abc and instrumental" },
  { field: "abc", type: "string", units: "ABC text", bounds: `≤ ${YUE2_MAX_SCORE_BYTES} UTF-8, no NUL`, engineDefault: "", appDefault: "omit", stage: "planning", ui: "YuE2 settings", runner: "abc", dependsOn: "non-empty skips yue-plan; instrumental rewrites voices" },
  { field: "lm_seed", type: "integer", units: "Philox key", bounds: "-1 or 0–2³²−1", engineDefault: "-1 random", appDefault: "audio seed", stage: "planning", ui: "YuE2 settings", runner: "lm_seed", dependsOn: "resolved before enqueue when −1" },
  { field: "abc_sampling", type: "object", units: "AR score", bounds: "see sampling", engineDefault: JSON.stringify(YUE2_ABC_SAMPLING), appDefault: "omit → engine", stage: "planning", ui: "Score sampling", runner: "abc_sampling", dependsOn: "unused when abc is supplied" },
  { field: "steps", type: "integer", units: "NAR midpoint steps", bounds: `1–${MAX_INFERENCE_STEPS}`, engineDefault: String(YUE2_DEFAULT_STEPS), appDefault: String(YUE2_DEFAULT_STEPS), stage: "synthesis", ui: "YuE2 settings", runner: "steps", dependsOn: "" },
  { field: "cfg_scale", type: "float", units: "semantic CFG", bounds: "-1 or 0–10", engineDefault: String(YUE2_ENGINE_CFG_SCALE), appDefault: "omit → protocol", stage: "synthesis", ui: "YuE2 settings", runner: "cfg_scale", dependsOn: "−1 → 1.0 full/melody, 1.01 off" },
  { field: "semantic_sampling", type: "object", units: "AR codes", bounds: "see sampling", engineDefault: JSON.stringify(YUE2_SEMANTIC_SAMPLING), appDefault: "omit → engine", stage: "synthesis", ui: "Audio token sampling", runner: "semantic_sampling", dependsOn: "unused when semantic_tokens is supplied" },
  { field: "peak_clip", type: "integer", units: "ppm percentile", bounds: "0–999", engineDefault: String(YUE2_ENGINE_PEAK_CLIP), appDefault: String(YUE2_APP_PEAK_CLIP), stage: "output", ui: "YuE2 settings", runner: "peak_clip", dependsOn: "0 is true peak; ignored by wav32" },
] as const;
