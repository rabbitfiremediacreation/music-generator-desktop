// @vitest-environment happy-dom
import "@testing-library/jest-dom/vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, expect, it } from "vitest";
import { I18nProvider } from "./react/i18n";
import { AceXlSftFields } from "./ace-xl-sft-fields";
import {
  CATALOG_RECOMMENDED_STEPS,
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_LM_CFG_SCALE,
  DEFAULT_SHIFT,
  ENGINE_AUTO_STEPS,
  FILES,
  NON_DEFAULT_REGRESSION,
  PRECISIONS,
  compatibleOnModelChange,
  defaults,
  durationBounds,
  effective,
  effectiveSteps,
  lmApplies,
  matches,
  matchesSelection,
  precision,
  recommendedSteps,
  requestFromEditor,
  restoreFromSong,
  validate,
} from "./ace-xl-sft";

afterEach(() => cleanup());

it("recognizes every published XL-SFT precision and rejects standard SFT and XL turbo siblings", () => {
  expect(PRECISIONS).toEqual(["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
  expect(FILES).toHaveLength(PRECISIONS.length);
  for (const file of FILES) {
    expect(matches(file)).toBe(true);
    expect(precision(file)).toBe(file.replace("acestep-v15-xl-sft-", "").replace(".gguf", ""));
    expect(matchesSelection({ provider: "ace-step", synthesis: `/models/${file}`, language: "acestep-5Hz-lm-0.6B-Q8_0.gguf" })).toBe(true);
  }
  expect(matches("acestep-v15-sft-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-xl-sftturbo50-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-xl-turbo-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-xl-base-Q8_0.gguf")).toBe(false);
});

it("uses catalog 80 on GPU and engine auto 50 when steps are omitted", () => {
  expect(defaults()).toMatchObject({
    inference_steps: CATALOG_RECOMMENDED_STEPS,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    shift: DEFAULT_SHIFT,
    lm_cfg_scale: DEFAULT_LM_CFG_SCALE,
    use_cot_caption: false,
  });
  expect(effectiveSteps(0)).toBe(ENGINE_AUTO_STEPS);
  expect(effectiveSteps(undefined)).toBe(ENGINE_AUTO_STEPS);
  expect(effective({ inference_steps: 0 })).toMatchObject({ inference_steps: 50, guidance_scale: 1, shift: 1 });
  expect(restoreFromSong({ inference_steps: 0 })).toMatchObject({ inference_steps: 50, guidance_scale: 1, shift: 1 });
  expect(restoreFromSong({})).toMatchObject({ inference_steps: 50, lm_temperature: 0.85, use_cot_caption: false });
  expect(recommendedSteps("gpu")).toBe(80);
  expect(recommendedSteps("cpu")).toBe(30);
});

it("keeps an explicit non-default through editor mapping and rejects out-of-range values", () => {
  expect(validate(NON_DEFAULT_REGRESSION)).toBeUndefined();
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    inference_steps: 80, guidance_scale: 1.8, shift: 2.5, lm_temperature: 0.65, lm_cfg_scale: 3, keep_caption: false, use_cot_caption: true,
  });
  expect(effective(NON_DEFAULT_REGRESSION).inference_steps).toBe(80);
  expect(validate({ inference_steps: 201 })).toBe("ace_xl_sft_invalid_steps");
  expect(validate({ inference_steps: 80, guidance_scale: 11 })).toBe("ace_xl_sft_invalid_guidance");
  expect(validate({ inference_steps: 80, shift: 11 })).toBe("ace_xl_sft_invalid_shift");
});

it("restores nested ace shift and cfg_scale as guidance", () => {
  expect(restoreFromSong({ inference_steps: 80, ace: { shift: 2.5, lm_cfg_scale: 3 }, cfg_scale: 1.8 })).toMatchObject({
    inference_steps: 80, shift: 2.5, guidance_scale: 1.8, lm_cfg_scale: 3,
  });
});

it("restores a historical 50-step job as-is and drops extras when leaving the family", () => {
  const saved = restoreFromSong({ inference_steps: 50, guidance_scale: 1.8, shift: 2.5, model_selection: { provider: "ace-step", synthesis: FILES[4], language: "lm.gguf" } });
  expect(saved.inference_steps).toBe(50);
  expect(saved.guidance_scale).toBe(1.8);
  const next = compatibleOnModelChange({ inference_steps: 80, guidance_scale: 1.8, shift: 2.5 }, "acestep-v15-sft-Q8_0.gguf");
  expect(next.inference_steps).toBe(80);
  expect(next.guidance_scale).toBeUndefined();
  expect(next.shift).toBeUndefined();
});

it("treats LM sampling as text-to-music only", () => {
  expect(lmApplies()).toBe(true);
  expect(lmApplies("text2music")).toBe(true);
  expect(lmApplies("cover")).toBe(false);
  expect(lmApplies("lego")).toBe(false);
  expect(durationBounds(false)).toEqual({ min: 10, max: 600 });
  expect(durationBounds(true).max).toBe(900);
});

it("lets the editor change guidance and turn on optional LM caption planning", () => {
  function Harness() {
    const [values, setValues] = useState({ ...NON_DEFAULT_REGRESSION });
    return <AceXlSftFields values={values} update={patch => setValues(current => ({ ...current, ...patch }))} />;
  }
  render(<I18nProvider><Harness /></I18nProvider>);
  const guidance = screen.getByRole("slider", { name: "Guidance" });
  expect(guidance).toHaveValue("1.8");
  fireEvent.change(guidance, { target: { value: "1" } });
  expect(guidance).toHaveValue("1");
  expect(screen.getByRole("switch", { name: "Let the language model rewrite the caption" })).toBeChecked();
  fireEvent.click(screen.getByRole("switch", { name: "Let the language model rewrite the caption" }));
  expect(screen.getByRole("switch", { name: "Let the language model rewrite the caption" })).not.toBeChecked();
  fireEvent.click(screen.getByRole("button", { name: "Model default" }));
  expect(screen.getByRole("slider", { name: "Guidance" })).toHaveValue(String(DEFAULT_GUIDANCE_SCALE));
  expect(screen.getByRole("slider", { name: "Shift" })).toHaveValue(String(DEFAULT_SHIFT));
  expect(screen.getByRole("slider", { name: "LM CFG" })).toHaveValue(String(DEFAULT_LM_CFG_SCALE));
  expect(screen.getByRole("switch", { name: "Let the language model rewrite the caption" })).not.toBeChecked();
});
