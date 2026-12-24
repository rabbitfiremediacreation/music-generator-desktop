/** ACE-Step generation options shared by every ACE family. */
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
