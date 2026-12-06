// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, expect, it } from "vitest";
import { I18nProvider } from "./react/i18n";
import { AceSftTurbo50Fields } from "./ace-sftturbo50-fields";
import {
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_INFERENCE_STEPS,
  DEFAULT_LM_CFG_SCALE,
  DEFAULT_SHIFT,
  ACE_SFTTURBO50_PROFILE,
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
} from "./ace-sftturbo50";

afterEach(() => cleanup());

it("recognizes every published SFTTURBO50 precision and rejects XL and turbo siblings", () => {
  expect(PRECISIONS).toEqual(["BF16", "Q8_0"]);
  expect(FILES).toHaveLength(PRECISIONS.length);
  for (const file of FILES) {
    expect(matches(file)).toBe(true);
    expect(precision(file)).toBe(file.replace("acestep-v15-sftturbo50-", "").replace(".gguf", ""));
    expect(matchesSelection({ provider: "ace-step", synthesis: `/models/${file}`, language: "acestep-5Hz-lm-0.6B-Q8_0.gguf" })).toBe(true);
  }
  expect(matches("acestep-v15-xl-sftturbo50-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-turbo-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-sft-Q8_0.gguf")).toBe(false);
  expect(ACE_SFTTURBO50_PROFILE.turbo).toBe(true);
  expect(ACE_SFTTURBO50_PROFILE.engineAutoSteps).toBe(8);
  expect(ACE_SFTTURBO50_PROFILE.engineAutoShift).toBe(3);
  expect(ACE_SFTTURBO50_PROFILE.precisions).toEqual(["BF16", "Q8_0"]);
});

it("uses the pinned turbo-merge defaults for missing or sentinel values", () => {
  expect(defaults()).toMatchObject({
    inference_steps: DEFAULT_INFERENCE_STEPS,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    shift: DEFAULT_SHIFT,
    lm_cfg_scale: DEFAULT_LM_CFG_SCALE,
    use_cot_caption: true,
  });
  expect(effectiveSteps(0)).toBe(8);
  expect(effectiveSteps(undefined)).toBe(8);
  expect(effective({ inference_steps: 0 })).toMatchObject({ inference_steps: 8, guidance_scale: 1, shift: 3 });
  expect(restoreFromSong({ inference_steps: 0 })).toMatchObject({ inference_steps: 8, guidance_scale: 1, shift: 3 });
  expect(restoreFromSong({})).toMatchObject({ inference_steps: 8, lm_temperature: 0.85 });
  expect(restoreFromSong({ ace: { shift: 2, guidance_scale: 0.8 } })).toMatchObject({ shift: 2, guidance_scale: 0.8 });
});

it("keeps an explicit non-default through editor mapping and rejects out-of-range values", () => {
  expect(validate(NON_DEFAULT_REGRESSION)).toBeUndefined();
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    inference_steps: 12, guidance_scale: 1.5, shift: 2, lm_temperature: 0.65, lm_cfg_scale: 2.5, keep_caption: true,
  });
  expect(effective(NON_DEFAULT_REGRESSION).inference_steps).toBe(12);
  expect(validate({ inference_steps: 201 })).toBe("ace_sftturbo50_invalid_steps");
  expect(validate({ inference_steps: 8, guidance_scale: 16 })).toBe("ace_sftturbo50_invalid_guidance");
  expect(validate({ inference_steps: 8, shift: 6 })).toBe("ace_sftturbo50_invalid_shift");
});

it("restores a historical 8-step job as-is and drops merge-only fields when leaving the family", () => {
  const saved = restoreFromSong({ inference_steps: 8, guidance_scale: 1.5, shift: 2, model_selection: { provider: "ace-step", synthesis: FILES[1], language: "lm.gguf" } });
  expect(saved.inference_steps).toBe(8);
  expect(saved.guidance_scale).toBe(1.5);
  const next = compatibleOnModelChange({ inference_steps: 12, guidance_scale: 1.5, shift: 2, ace: { shift: 2, solver: "euler" } }, "acestep-v15-sft-Q8_0.gguf");
  expect(next.inference_steps).toBe(12);
  expect(next.guidance_scale).toBeUndefined();
  expect(next.shift).toBeUndefined();
  expect(next.ace?.shift).toBeUndefined();
  expect(next.ace?.solver).toBe("euler");
});

it("treats LM sampling as text-to-music only", () => {
  expect(lmApplies()).toBe(true);
  expect(lmApplies("text2music")).toBe(true);
  expect(lmApplies("cover")).toBe(false);
  expect(lmApplies("lego")).toBe(false);
  expect(durationBounds(false)).toEqual({ min: 10, max: 600 });
  expect(durationBounds(true).max).toBe(900);
});

it("lets the editor change guidance away from the turbo-merge default", () => {
  function Harness() {
    const [values, setValues] = useState({ ...NON_DEFAULT_REGRESSION });
    return <AceSftTurbo50Fields values={values} update={patch => setValues(current => ({ ...current, ...patch }))} />;
  }
  render(<I18nProvider><Harness /></I18nProvider>);
  const guidance = screen.getByRole("slider", { name: "Guidance" }) as HTMLInputElement;
  expect(guidance.value).toBe("1.5");
  fireEvent.change(guidance, { target: { value: "1" } });
  expect(guidance.value).toBe("1");
  fireEvent.click(screen.getByRole("button", { name: "Model default" }));
  expect((screen.getByRole("slider", { name: "Guidance" }) as HTMLInputElement).value).toBe(String(DEFAULT_GUIDANCE_SCALE));
  expect((screen.getByRole("slider", { name: "Shift" }) as HTMLInputElement).value).toBe(String(DEFAULT_SHIFT));
  expect((screen.getByRole("slider", { name: "LM CFG" }) as HTMLInputElement).value).toBe(String(DEFAULT_LM_CFG_SCALE));
});
