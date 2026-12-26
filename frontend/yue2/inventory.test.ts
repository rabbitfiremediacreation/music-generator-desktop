import { expect, it } from "vitest";
import { yue2OptionsError } from "./Yue2Fields";
import {
  reusedYue2Options,
  YUE2_ABC_SAMPLING,
  YUE2_APP_PEAK_CLIP,
  YUE2_CONTROLS,
  YUE2_DEFAULT_STEPS,
  YUE2_ENGINE_CFG_SCALE,
  YUE2_ENGINE_PEAK_CLIP,
  YUE2_PINNED_GGML_REVISION,
  YUE2_PINNED_REVISION,
  YUE2_PRECISIONS,
  YUE2_SEMANTIC_SAMPLING,
} from "./inventory";

it("pins the same planning and synthesis contract for every YuE2 3B quant", () => {
  expect(YUE2_PINNED_REVISION).toBe("e646d5228911ae1b81ac2a261115a255848ce85f");
  expect(YUE2_PINNED_GGML_REVISION).toBe("ef4555b7aede4467a5de803b103615e0a5f30dd8");
  expect(YUE2_PRECISIONS).toEqual(["Q8_0", "Q6_K", "Q5_K_M", "BF16"]);
  expect(YUE2_DEFAULT_STEPS).toBe(32);
  expect(YUE2_APP_PEAK_CLIP).toBe(0);
  expect(YUE2_ENGINE_PEAK_CLIP).toBe(10);
  expect(YUE2_ENGINE_CFG_SCALE).toBe(-1);
  expect(YUE2_ABC_SAMPLING).toMatchObject({ temperature: 0.7, top_p: 0.9, top_k: 30, min_tokens: 32, max_tokens: 4096 });
  expect(YUE2_SEMANTIC_SAMPLING).toMatchObject({ temperature: 1, top_p: 0.95, top_k: 100, min_tokens: 200, max_tokens: 9000 });
  expect(YUE2_CONTROLS.map(control => control.field)).toEqual([
    "cot", "abc", "lm_seed", "abc_sampling", "steps", "cfg_scale", "semantic_sampling", "peak_clip",
  ]);
});

it("reuses a generated score when the stored job omitted abc", () => {
  expect(reusedYue2Options({ steps: 19 }, { abc: "X:1\nCDEF|" })).toEqual({ steps: 19, abc: "X:1\nCDEF|" });
  expect(reusedYue2Options({ abc: "X:1\nuser|" }, { abc: "X:1\ngenerated|" })).toEqual({ abc: "X:1\nuser|" });
  expect(reusedYue2Options(undefined, null)).toEqual({});
  const planned = { planned_score: "X:1\nCDEF|" };
  expect(reusedYue2Options({ steps: 19 }, planned as object)).toEqual({ steps: 19 });
});

it("rejects score reuse when planning is off and accepts a non-default sampling pair", () => {
  expect(yue2OptionsError({ cot: "off", abc: "X:1" }, false)).toBe("yue2_score_requires_planning");
  expect(yue2OptionsError({ cot: "off" }, true)).toBe("yue2_score_requires_planning");
  expect(yue2OptionsError({ steps: 19, cfg_scale: 1.25, semantic_sampling: { top_p: 0.75 } }, false)).toBeUndefined();
  expect(yue2OptionsError({ abc_sampling: { min_tokens: 40, max_tokens: 32 } }, false)).toBe("yue2_invalid_abc_sampling");
});
