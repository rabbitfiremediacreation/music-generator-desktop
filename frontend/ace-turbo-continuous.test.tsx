// @vitest-environment happy-dom
import "@testing-library/jest-dom/vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, expect, it } from "vitest";
import { I18nProvider } from "./react/i18n";
import { AceTurboContinuousFields } from "./ace-turbo-continuous-fields";
import {
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_INFERENCE_STEPS,
  DEFAULT_LM_CFG_SCALE,
  EXPERT_ONLY,
  FILES,
  NON_DEFAULT_REGRESSION,
  OPTIONAL_LM_FAMILIES,
  PRECISIONS,
  RECOMMENDED_CUSTOM_TIMESTEPS,
  compatibleOnModelChange,
  defaults,
  durationBounds,
  effective,
  effectiveSteps,
  lmApplies,
  matches,
  matchesSelection,
  parseCustomTimesteps,
  precision,
  requestFromEditor,
  restoreFromSong,
  validate,
} from "./ace-turbo-continuous";

afterEach(() => cleanup());

it("recognizes every published TURBO-CONTINUOUS precision and rejects turbo siblings", () => {
  expect(PRECISIONS).toEqual(["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
  expect(FILES).toHaveLength(PRECISIONS.length);
  for (const file of FILES) {
    expect(matches(file)).toBe(true);
    expect(precision(file)).toBe(file.replace("acestep-v15-turbo-continuous-", "").replace(".gguf", ""));
    expect(matchesSelection({ provider: "ace-step", synthesis: `/models/${file}`, language: "acestep-5Hz-lm-0.6B-Q8_0.gguf" })).toBe(true);
  }
  expect(matches("acestep-v15-turbo-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-turbo-shift1-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-turbo-shift3-BF16.gguf")).toBe(false);
  expect(matches("acestep-v15-sftturbo50-Q8_0.gguf")).toBe(false);
  expect(EXPERT_ONLY).toBe(true);
  expect(OPTIONAL_LM_FAMILIES).toEqual(["acestep-5Hz-lm-0.6B", "acestep-5Hz-lm-1.7B", "acestep-5Hz-lm-4B"]);
});

it("uses the pinned turbo-continuous defaults for missing or sentinel values", () => {
  expect(defaults()).toMatchObject({
    inference_steps: DEFAULT_INFERENCE_STEPS,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    custom_timesteps: "",
    lm_cfg_scale: DEFAULT_LM_CFG_SCALE,
    use_cot_caption: true,
  });
  expect(effectiveSteps(0)).toBe(8);
  expect(effectiveSteps(undefined)).toBe(8);
  expect(effective({ inference_steps: 0 })).toMatchObject({ inference_steps: 8, guidance_scale: 1, custom_timesteps: "" });
  expect(restoreFromSong({ inference_steps: 0 })).toMatchObject({ inference_steps: 8, guidance_scale: 1 });
  expect(restoreFromSong({})).toMatchObject({ inference_steps: 8, lm_temperature: 0.85 });
});

it("keeps an explicit non-default through editor mapping and rejects out-of-range values", () => {
  expect(validate(NON_DEFAULT_REGRESSION)).toBeUndefined();
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    inference_steps: 12, guidance_scale: 1.5, lm_temperature: 0.65, lm_cfg_scale: 2.5, keep_caption: true,
  });
  expect(requestFromEditor(NON_DEFAULT_REGRESSION).custom_timesteps).toBeUndefined();
  expect(effective(NON_DEFAULT_REGRESSION).inference_steps).toBe(12);
  expect(validate({ inference_steps: 201 })).toBe("ace_turbo_continuous_invalid_steps");
  expect(validate({ inference_steps: 8, guidance_scale: 16 })).toBe("ace_turbo_continuous_invalid_guidance");
  expect(validate({ inference_steps: 8, custom_timesteps: "1" })).toBe("ace_turbo_continuous_invalid_custom_timesteps");
});

it("lets a custom continuous schedule override the requested step count", () => {
  expect(parseCustomTimesteps(RECOMMENDED_CUSTOM_TIMESTEPS)).toHaveLength(9);
  expect(effective({ inference_steps: 12, custom_timesteps: RECOMMENDED_CUSTOM_TIMESTEPS }).inference_steps).toBe(8);
  expect(requestFromEditor({ ...NON_DEFAULT_REGRESSION, custom_timesteps: RECOMMENDED_CUSTOM_TIMESTEPS }).custom_timesteps)
    .toBe(RECOMMENDED_CUSTOM_TIMESTEPS);
});

it("restores a historical 8-step job as-is and drops family-only fields when leaving", () => {
  const saved = restoreFromSong({ inference_steps: 8, guidance_scale: 1.5, custom_timesteps: RECOMMENDED_CUSTOM_TIMESTEPS, model_selection: { provider: "ace-step", synthesis: FILES[4], language: "lm.gguf" } });
  expect(saved.inference_steps).toBe(8);
  expect(saved.guidance_scale).toBe(1.5);
  expect(saved.custom_timesteps).toBe(RECOMMENDED_CUSTOM_TIMESTEPS);
  const next = compatibleOnModelChange({ inference_steps: 12, guidance_scale: 1.5, custom_timesteps: RECOMMENDED_CUSTOM_TIMESTEPS }, "acestep-v15-sft-Q8_0.gguf");
  expect(next.inference_steps).toBe(12);
  expect(next.guidance_scale).toBeUndefined();
  expect(next.custom_timesteps).toBeUndefined();
});

it("treats LM sampling as text-to-music only", () => {
  expect(lmApplies()).toBe(true);
  expect(lmApplies("text2music")).toBe(true);
  expect(lmApplies("cover")).toBe(false);
  expect(lmApplies("lego")).toBe(false);
  expect(durationBounds(false)).toEqual({ min: 10, max: 600 });
  expect(durationBounds(true).max).toBe(900);
});

it("lets the editor change guidance and a custom schedule away from the model default", () => {
  function Harness() {
    const [values, setValues] = useState({ ...NON_DEFAULT_REGRESSION });
    return <AceTurboContinuousFields values={values} update={patch => setValues(current => ({ ...current, ...patch }))} />;
  }
  render(<I18nProvider><Harness /></I18nProvider>);
  const guidance = screen.getByRole("slider", { name: "Guidance" });
  expect(guidance).toHaveValue("1.5");
  fireEvent.change(guidance, { target: { value: "1" } });
  expect(guidance).toHaveValue("1");
  const schedule = screen.getByRole("textbox", { name: "Custom timesteps" });
  fireEvent.change(schedule, { target: { value: RECOMMENDED_CUSTOM_TIMESTEPS } });
  expect(schedule).toHaveValue(RECOMMENDED_CUSTOM_TIMESTEPS);
  fireEvent.click(screen.getByRole("button", { name: "Model default" }));
  expect(screen.getByRole("slider", { name: "Guidance" })).toHaveValue(String(DEFAULT_GUIDANCE_SCALE));
  expect(screen.getByRole("slider", { name: "LM CFG" })).toHaveValue(String(DEFAULT_LM_CFG_SCALE));
  expect(screen.getByRole("textbox", { name: "Custom timesteps" })).toHaveValue("");
});
