/** MiniMax-Music3 generation-parameter inventory for the pinned audio.cpp v0.9.4 preview. */

export type MiniMaxParameterType = "integer" | "float" | "string" | "boolean";
export type MiniMaxUiPlacement = "direct" | "advanced" | "session" | "engine_fixed";
export type MiniMaxWavFormat = "wav16" | "wav24" | "wav32";

export interface MiniMaxParameter {
  id: string;
  kind: MiniMaxParameterType;
  units: string;
  min?: number;
  max?: number;
  default: number | string | boolean;
  runnerDefault: number | string | boolean;
  ui: MiniMaxUiPlacement;
  runnerField: string;
  dependsOn: string[];
}

export interface MiniMaxOptions {
  num_inference_steps?: number;
  guidance_scale?: number;
  ar_guidance_scale?: number;
  top_k?: number;
  flow_uncond_interval?: number;
  flow_uncond_warmup?: number;
  ensemble_takes?: number;
  ensemble_prefix_frames?: number;
  flow_chunk_hop_frames?: number;
  mem_saver?: boolean;
  output_format?: MiniMaxWavFormat;
}

export const MINIMAX_PINNED_RUNTIME = "audio.cpp";
export const MINIMAX_PINNED_RUNTIME_REVISION = "f7ac446fb75e594a6913c846bea6c85b637f6ac0";
export const MINIMAX_PINNED_RUNTIME_TAG = "v0.9.4";
export const MINIMAX_PINNED_GGUF_REVISION = "46fe77f8bb395ccdbe797d784225f7b84866e7ce";
export const MINIMAX_PINNED_UPSTREAM_REVISION = "1b525ccb685ae809f33027c51c351eeb5833cf72";
export const MINIMAX_PINNED_PRECISION = "q4-0-q8-0-q4-0";
export const MINIMAX_MODE = "offline";
export const MINIMAX_MAX_INFERENCE_STEPS = 200;
export const MINIMAX_DEFAULT_FLOW_STEPS = 30;
export const MINIMAX_DEFAULT_GUIDANCE_SCALE = 1.7;
export const MINIMAX_DEFAULT_AR_GUIDANCE_SCALE = 1.5;
export const MINIMAX_DEFAULT_TOP_K = 50;
export const MINIMAX_DEFAULT_MEM_SAVER = true;
export const MINIMAX_DEFAULT_WAV_FORMAT: MiniMaxWavFormat = "wav16";

const PARAMETERS: MiniMaxParameter[] = [
  {
    id: "caption",
    kind: "string",
    units: "structured prompt",
    default: "",
    runnerDefault: "",
    ui: "direct",
    runnerField: "--text",
    dependsOn: [],
  },
  {
    id: "lyrics",
    kind: "string",
    units: "lyrics with section tags",
    default: "",
    runnerDefault: "",
    ui: "direct",
    runnerField: "lyrics",
    dependsOn: [],
  },
  {
    id: "duration",
    kind: "float",
    units: "seconds (AR frame budget)",
    min: 10,
    max: 300,
    default: 90,
    runnerDefault: 20,
    ui: "direct",
    runnerField: "duration_sec",
    dependsOn: ["ignore_recommended_duration"],
  },
  {
    id: "seed",
    kind: "integer",
    units: "u32 seed",
    min: 0,
    max: 4_294_967_295,
    default: -1,
    runnerDefault: 0,
    ui: "direct",
    runnerField: "seed",
    dependsOn: [],
  },
  {
    id: "num_inference_steps",
    kind: "integer",
    units: "flow Euler steps / chunk",
    min: 1,
    max: MINIMAX_MAX_INFERENCE_STEPS,
    default: MINIMAX_DEFAULT_FLOW_STEPS,
    runnerDefault: MINIMAX_DEFAULT_FLOW_STEPS,
    ui: "advanced",
    runnerField: "num_inference_steps",
    dependsOn: [],
  },
  {
    id: "guidance_scale",
    kind: "float",
    units: "flow CFG",
    min: Number.MIN_VALUE,
    max: 20,
    default: MINIMAX_DEFAULT_GUIDANCE_SCALE,
    runnerDefault: MINIMAX_DEFAULT_GUIDANCE_SCALE,
    ui: "advanced",
    runnerField: "guidance_scale",
    dependsOn: [],
  },
  {
    id: "ar_guidance_scale",
    kind: "float",
    units: "AR semantic/depth CFG",
    min: Number.MIN_VALUE,
    max: 20,
    default: MINIMAX_DEFAULT_AR_GUIDANCE_SCALE,
    runnerDefault: MINIMAX_DEFAULT_AR_GUIDANCE_SCALE,
    ui: "advanced",
    runnerField: "ar_guidance_scale",
    dependsOn: [],
  },
  {
    id: "top_k",
    kind: "integer",
    units: "semantic/residual top-k",
    min: 1,
    max: 4096,
    default: MINIMAX_DEFAULT_TOP_K,
    runnerDefault: MINIMAX_DEFAULT_TOP_K,
    ui: "advanced",
    runnerField: "top_k",
    dependsOn: [],
  },
  {
    id: "flow_uncond_interval",
    kind: "integer",
    units: "CFG reuse interval",
    min: 0,
    max: MINIMAX_MAX_INFERENCE_STEPS,
    default: 1,
    runnerDefault: 1,
    ui: "advanced",
    runnerField: "flow_uncond_interval",
    dependsOn: ["num_inference_steps"],
  },
  {
    id: "flow_uncond_warmup",
    kind: "integer",
    units: "CFG warmup steps",
    min: 0,
    max: MINIMAX_MAX_INFERENCE_STEPS,
    default: 2,
    runnerDefault: 2,
    ui: "advanced",
    runnerField: "flow_uncond_warmup",
    dependsOn: ["flow_uncond_interval"],
  },
  {
    id: "flow_chunk_hop_frames",
    kind: "integer",
    units: "AR frames (~25/s)",
    min: 0,
    max: 16_384,
    default: 0,
    runnerDefault: 0,
    ui: "advanced",
    runnerField: "flow_chunk_hop_frames",
    dependsOn: [],
  },
  {
    id: "ensemble_takes",
    kind: "integer",
    units: "batched AR takes",
    min: 1,
    max: 1,
    default: 1,
    runnerDefault: 1,
    ui: "engine_fixed",
    runnerField: "ensemble_takes",
    dependsOn: [],
  },
  {
    id: "ensemble_prefix_frames",
    kind: "integer",
    units: "shared intro AR frames (~25/s)",
    min: 0,
    max: 16_384,
    default: 0,
    runnerDefault: 0,
    ui: "engine_fixed",
    runnerField: "ensemble_prefix_frames",
    dependsOn: ["ensemble_takes"],
  },
  {
    id: "language_model_gguf",
    kind: "string",
    units: "component filename",
    default: "language_model_q4_0.gguf",
    runnerDefault: "language_model_q4_0.gguf",
    ui: "engine_fixed",
    runnerField: "minimax_music3.language_model_gguf",
    dependsOn: [MINIMAX_PINNED_PRECISION],
  },
  {
    id: "rvq_depth_decoder_gguf",
    kind: "string",
    units: "component filename",
    default: "rvq_depth_decoder_q8_0.gguf",
    runnerDefault: "rvq_depth_decoder_q8_0.gguf",
    ui: "engine_fixed",
    runnerField: "minimax_music3.rvq_depth_decoder_gguf",
    dependsOn: [MINIMAX_PINNED_PRECISION],
  },
  {
    id: "flow_transformer_gguf",
    kind: "string",
    units: "component filename",
    default: "transformer_q4_0.gguf",
    runnerDefault: "transformer_q4_0.gguf",
    ui: "engine_fixed",
    runnerField: "minimax_music3.flow_transformer_gguf",
    dependsOn: [MINIMAX_PINNED_PRECISION],
  },
  {
    id: "mem_saver",
    kind: "boolean",
    units: "memory staging",
    default: MINIMAX_DEFAULT_MEM_SAVER,
    runnerDefault: MINIMAX_DEFAULT_MEM_SAVER,
    ui: "advanced",
    runnerField: "minimax_music3.mem_saver",
    dependsOn: [],
  },
  {
    id: "output_format",
    kind: "string",
    units: "WAV sample format",
    default: MINIMAX_DEFAULT_WAV_FORMAT,
    runnerDefault: "pcm16",
    ui: "advanced",
    runnerField: "--out-format",
    dependsOn: [],
  },
];

export const MINIMAX_MUSIC3_PROFILE = {
  provider: "minimax-music3",
  family: "minimax_music3",
  mode: MINIMAX_MODE,
  precision: MINIMAX_PINNED_PRECISION,
  runtime: MINIMAX_PINNED_RUNTIME,
  revision: MINIMAX_PINNED_RUNTIME_REVISION,
  tag: MINIMAX_PINNED_RUNTIME_TAG,
  ggufRevision: MINIMAX_PINNED_GGUF_REVISION,
  upstreamRevision: MINIMAX_PINNED_UPSTREAM_REVISION,
  releaseHold: true,
  parameters: PARAMETERS,
};

export function minimaxParameter(id: string): MiniMaxParameter | undefined {
  return MINIMAX_MUSIC3_PROFILE.parameters.find(parameter => parameter.id === id);
}

export function minimaxField(
  params: { minimax?: MiniMaxOptions } & Record<string, unknown>,
  field: keyof Omit<MiniMaxOptions, "mem_saver" | "output_format">,
): number | undefined {
  return params.minimax?.[field] ?? (typeof params[field] === "number" ? params[field] as number : undefined);
}

export function minimaxOptionsError(options: MiniMaxOptions): string | undefined {
  const steps = options.num_inference_steps;
  if (steps !== undefined && (!Number.isInteger(steps) || steps < 1 || steps > MINIMAX_MAX_INFERENCE_STEPS)) {
    return "minimax_invalid_options";
  }
  for (const scale of [options.guidance_scale, options.ar_guidance_scale]) {
    if (scale !== undefined && !(Number.isFinite(scale) && scale > 0 && scale <= 20)) return "minimax_invalid_options";
  }
  if (options.top_k !== undefined && (!Number.isInteger(options.top_k) || options.top_k < 1 || options.top_k > 4096)) {
    return "minimax_invalid_options";
  }
  if (options.ensemble_takes !== undefined && options.ensemble_takes !== 1) return "minimax_ensemble_unsupported";
}
