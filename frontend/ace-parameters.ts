/** Reusable ACE-Step family generation-parameter types. Variant descriptors live beside this file. */

export type AceParameterType = "integer" | "float" | "boolean" | "enum" | "string";
export type AceUiPlacement = "direct" | "advanced" | "session" | "engine_fixed";

export interface AceParameter {
  id: string;
  kind: AceParameterType;
  units: string;
  min?: number;
  max?: number;
  default: number | string | boolean;
  runnerAuto?: number | string | boolean;
  ui: AceUiPlacement;
  runnerField: string;
  dependsOn: string[];
}

export interface AceProfile {
  family: string;
  turbo: boolean;
  engineAutoSteps: number;
  catalogRecommendedSteps: number;
  engineAutoShift: number;
  engineAutoGuidance: number;
  precisions: string[];
  optionalLmFamilies: string[];
  lmRequiredForText2music: boolean;
  parameters: AceParameter[];
}

export const ACE_PINNED_SOURCE = "https://github.com/ServeurpersoCom/acestep.cpp";
export const ACE_PINNED_REVISION = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";
export const ACE_PINNED_ENGINE_LABEL = "b7ba6d9-sandbox2-steps200";
export const ACE_MAX_INFERENCE_STEPS = 200;
export const ACE_CPU_SESSION_STEPS_CAP = 30;

export interface AceOptions {
  guidance_scale?: number;
  shift?: number;
  lm_cfg_scale?: number;
  lm_top_p?: number;
  lm_top_k?: number;
  solver?: string;
  stork_substeps?: number;
  dcw_scaler?: number;
  dcw_high_scaler?: number;
  dcw_mode?: string;
  custom_timesteps?: string;
  adapter?: string;
  adapter_scale?: number;
  audio_cover_strength?: number;
  cover_noise_strength?: number;
  repainting_start?: number;
  repainting_end?: number;
  track?: string;
  lm_seed?: number;
  lm_negative_prompt?: string;
  skip_lm?: boolean;
  audio_codes?: string;
  latent_shift?: number;
  latent_rescale?: number;
  output_format?: "wav16" | "wav24" | "wav32" | "mp3";
  peak_clip?: number;
  mp3_bitrate?: number;
}

export function aceField(params: { ace?: AceOptions } & AceOptions, field: keyof AceOptions): unknown {
  return params.ace?.[field] ?? params[field];
}
