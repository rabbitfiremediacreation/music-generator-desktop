// @vitest-environment happy-dom
import "@testing-library/jest-dom/vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, expect, it } from "vitest";
import { I18nProvider } from "./react/i18n";
import { AceXlBaseFields } from "./ace-xl-base-fields";
import {
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_INFERENCE_STEPS,
  DEFAULT_LM_CFG_SCALE,
  DEFAULT_SHIFT,
  ENGINE_AUTO_GUIDANCE_SCALE,
  ENGINE_AUTO_SHIFT,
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
  requestFromEditor,
  restoreFromSong,
  validate,
} from "./ace-xl-base";

afterEach(() => cleanup());

it("recognizes every published XL-BASE precision and rejects BASE and XL siblings", () => {
  expect(PRECISIONS).toEqual(["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
  expect(FILES).toHaveLength(PRECISIONS.length);
  for (const file of FILES) {
    expect(matches(file)).toBe(true);
    expect(precision(file)).toBe(file.replace("acestep-v15-xl-base-", "").replace(".gguf", ""));
    expect(matchesSelection({ provider: "ace-step", synthesis: `/models/${file}`, language: "acestep-5Hz-lm-0.6B-Q8_0.gguf" })).toBe(true);
  }
  expect(matches("acestep-v15-base-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-xl-sft-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-xl-turbo-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-xl-sftturbo50-Q8_0.gguf")).toBe(false);
});

it("uses catalog 80 and official CFG 7 / shift 3 for new jobs, not ace-server autos", () => {
  expect(defaults()).toMatchObject({
    inference_steps: DEFAULT_INFERENCE_STEPS,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    shift: DEFAULT_SHIFT,
    lm_cfg_scale: DEFAULT_LM_CFG_SCALE,
    use_cot_caption: false,
  });
  expect(effectiveSteps(0)).toBe(80);
  expect(effectiveSteps(undefined)).toBe(80);
  expect(effective({ inference_steps: 0 })).toMatchObject({ inference_steps: 80, guidance_scale: 7, shift: 3 });
});

it("restores omitted historical jobs with the pinned ace-server autos", () => {
  expect(restoreFromSong({ inference_steps: 0 })).toMatchObject({
    inference_steps: ENGINE_AUTO_STEPS, guidance_scale: ENGINE_AUTO_GUIDANCE_SCALE, shift: ENGINE_AUTO_SHIFT,
  });
  expect(restoreFromSong({})).toMatchObject({ inference_steps: 50, guidance_scale: 1, shift: 1, lm_temperature: 0.85 });
  expect(restoreFromSong({ inference_steps: 80, guidance_scale: 7, shift: 3 }).inference_steps).toBe(80);
});

it("keeps an explicit non-default through editor mapping and rejects out-of-range values", () => {
  expect(validate(NON_DEFAULT_REGRESSION)).toBeUndefined();
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    inference_steps: 120, guidance_scale: 5, shift: 2, lm_temperature: 0.65, lm_cfg_scale: 3, keep_caption: true,
  });
  expect(effective(NON_DEFAULT_REGRESSION).inference_steps).toBe(120);
  expect(validate({ inference_steps: 201 })).toBe("ace_xl_base_invalid_steps");
  expect(validate({ inference_steps: 80, guidance_scale: 21 })).toBe("ace_xl_base_invalid_guidance");
  expect(validate({ inference_steps: 80, shift: 11 })).toBe("ace_xl_base_invalid_shift");
});

it("restores a stored 120-step job as-is and drops CFG fields when leaving the family", () => {
  const saved = restoreFromSong({ inference_steps: 120, guidance_scale: 5, shift: 2, model_selection: { provider: "ace-step", synthesis: FILES[4], language: "lm.gguf" } });
  expect(saved.inference_steps).toBe(120);
  expect(saved.guidance_scale).toBe(5);
  const next = compatibleOnModelChange({ inference_steps: 120, guidance_scale: 5, shift: 2 }, "acestep-v15-sft-Q8_0.gguf");
  expect(next.inference_steps).toBe(120);
  expect(next.guidance_scale).toBeUndefined();
  expect(next.shift).toBeUndefined();
});

it("treats LM sampling as required for text-to-music, lego and complete", () => {
  expect(lmApplies()).toBe(true);
  expect(lmApplies("text2music")).toBe(true);
  expect(lmApplies("lego")).toBe(true);
  expect(lmApplies("complete")).toBe(true);
  expect(lmApplies("cover")).toBe(false);
  expect(lmApplies("extract")).toBe(false);
  expect(durationBounds(false)).toEqual({ min: 10, max: 600 });
  expect(durationBounds(true).max).toBe(900);
});

it("lets the editor change guidance away from the official XL-BASE default", () => {
  function Harness() {
    const [values, setValues] = useState({ ...defaults(), restoreModelDefaults: false });
    return <AceXlBaseFields values={values} update={patch => setValues(current => ({ ...current, ...patch }))} />;
  }
  render(<I18nProvider><Harness /></I18nProvider>);
  const guidance = screen.getByRole("slider", { name: "Guidance" });
  expect(guidance).toHaveValue(String(DEFAULT_GUIDANCE_SCALE));
  fireEvent.change(guidance, { target: { value: "5" } });
  expect(guidance).toHaveValue("5");
  fireEvent.click(screen.getByRole("button", { name: "Model default" }));
  expect(screen.getByRole("slider", { name: "Shift" })).toHaveValue(String(DEFAULT_SHIFT));
});
