import { expect, it } from "vitest";
import {
  ACE_TURBO_DEFAULT_SHIFT, ACE_TURBO_DEFAULT_STEPS, ACE_TURBO_PRECISIONS,
  aceTurboFromParams, aceTurboOptionsError, aceTurboRunnerValues, isAceTurboSynthesis,
} from "./ace-turbo";

it("matches every Standard TURBO precision and excludes sibling families", () => {
  for (const precision of ACE_TURBO_PRECISIONS) {
    expect(isAceTurboSynthesis(`acestep-v15-turbo-${precision}.gguf`)).toBe(true);
  }
  expect(isAceTurboSynthesis("acestep-v15-turbo-continuous-Q8_0.gguf")).toBe(false);
  expect(isAceTurboSynthesis("acestep-v15-turbo-shift1-Q8_0.gguf")).toBe(false);
  expect(isAceTurboSynthesis("acestep-v15-turbo-shift3-Q6_K.gguf")).toBe(false);
  expect(isAceTurboSynthesis("acestep-v15-xl-turbo-Q8_0.gguf")).toBe(false);
  expect(isAceTurboSynthesis("acestep-v15-sft-Q8_0.gguf")).toBe(false);
});

it("restores old songs without turbo fields as omitted editor values", () => {
  expect(aceTurboFromParams({})).toEqual({});
  expect(aceTurboFromParams({
    ace_turbo: { shift: 2.5, guidance_scale: 0.5 },
    use_cot_caption: true,
  })).toMatchObject({ shift: 2.5, guidance_scale: 0.5, use_cot_caption: true });
  expect(aceTurboFromParams({ ace: { shift: 2.5, guidance_scale: 1.4 } })).toMatchObject({
    shift: 2.5, guidance_scale: 1.4,
  });
  expect(aceTurboFromParams({ ace_turbo: {}, cfg_scale: 1.4 })).toMatchObject({ guidance_scale: 1.4 });
});

it("sends a non-default shift and step count in the runner values", () => {
  expect(aceTurboRunnerValues({ shift: 2.5, guidance_scale: 0.5 }, 12)).toMatchObject({
    inference_steps: 12,
    guidance_scale: 0.5,
    shift: 2.5,
    lm_mode: "generate",
  });
  expect(aceTurboRunnerValues({}, 0).inference_steps).toBe(ACE_TURBO_DEFAULT_STEPS);
  expect(aceTurboRunnerValues({}, 0).shift).toBe(ACE_TURBO_DEFAULT_SHIFT);
});

it("rejects LM controls without a language model and inspire mode in the song editor", () => {
  expect(aceTurboOptionsError({ lm_cfg_scale: 1.5 }, false)).toBe("ace_turbo_lm_controls_require_language_model");
  expect(aceTurboOptionsError({ lm_cfg_scale: 1.5 }, true)).toBeUndefined();
  expect(aceTurboOptionsError({ lm_mode: "inspire" as never }, true)).toBe("ace_turbo_lm_mode_requires_generate");
  expect(aceTurboOptionsError({ stork_substeps: 8 }, true)).toBe("ace_turbo_stork_requires_stork4");
  expect(aceTurboOptionsError({ custom_timesteps: "0.5" }, true)).toBe("ace_turbo_invalid_custom_timesteps");
  expect(aceTurboOptionsError({ custom_timesteps: "0.97,0" }, true)).toBeUndefined();
});
