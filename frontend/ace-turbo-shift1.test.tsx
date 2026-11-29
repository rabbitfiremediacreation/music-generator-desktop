// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { I18nProvider } from "./react/i18n";
import { AceTurboShift1Fields } from "./ace-turbo-shift1-fields";
import catalog from "../models/catalog.json";
import {
  ACE_TURBO_SHIFT1_PROFILE,
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_INFERENCE_STEPS,
  DEFAULT_LM_CFG_SCALE,
  DEFAULT_SHIFT,
  ENGINE_AUTO_SHIFT,
  FAMILY,
  FILES,
  NON_DEFAULT_REGRESSION,
  PRECISIONS,
  aceTurboShift1Parameter,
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
  restoreShift,
  validate,
} from "./ace-turbo-shift1";
import { ACE_PINNED_REVISION } from "./ace-parameters";

afterEach(() => cleanup());

it("recognizes every catalog TURBO-SHIFT1 precision and rejects shift3 and generic turbo", () => {
  expect(FAMILY).toBe("acestep-v15-turbo-shift1");
  expect(PRECISIONS).toEqual(["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
  expect(ACE_TURBO_SHIFT1_PROFILE.turbo).toBe(true);
  expect(ACE_TURBO_SHIFT1_PROFILE.engineAutoSteps).toBe(8);
  expect(ACE_TURBO_SHIFT1_PROFILE.catalogRecommendedSteps).toBe(8);
  expect(ACE_TURBO_SHIFT1_PROFILE.engineAutoShift).toBe(ENGINE_AUTO_SHIFT);
  expect(aceTurboShift1Parameter("shift")?.default).toBe(DEFAULT_SHIFT);
  expect(aceTurboShift1Parameter("shift")?.runnerAuto).toBe(ENGINE_AUTO_SHIFT);
  expect(ACE_PINNED_REVISION).toBe("b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253");
  const pinned = catalog.models.filter(model => model.family === FAMILY);
  expect(pinned.map(model => model.file)).toEqual([...FILES]);
  for (const model of pinned) {
    expect(matches(model.file)).toBe(true);
    expect(precision(model.file)).toBe(model.precision);
    expect(model.recommended_steps).toBe(8);
    expect(matchesSelection({ provider: "ace-step", synthesis: `/models/${model.file}`, language: "acestep-5Hz-lm-0.6B-Q8_0.gguf" })).toBe(true);
  }
  expect(catalog.expert_families).toContain(FAMILY);
  expect(matches("acestep-v15-turbo-shift3-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-turbo-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-turbo-continuous-Q8_0.gguf")).toBe(false);
  expect(precision("acestep-v15-turbo-shift3-Q8_0.gguf")).toBeUndefined();
});

it("uses shift 1 as the model default and treats omitted historical jobs as turbo auto 3", () => {
  expect(defaults()).toMatchObject({
    inference_steps: DEFAULT_INFERENCE_STEPS,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    shift: DEFAULT_SHIFT,
    lm_cfg_scale: DEFAULT_LM_CFG_SCALE,
    use_cot_caption: true,
  });
  expect(effectiveSteps(0)).toBe(8);
  expect(effective({ inference_steps: 0 })).toMatchObject({ inference_steps: 8, guidance_scale: 1, shift: 1 });
  expect(restoreShift({})).toBe(ENGINE_AUTO_SHIFT);
  expect(restoreFromSong({ inference_steps: 0 })).toMatchObject({ inference_steps: 8, shift: ENGINE_AUTO_SHIFT });
  expect(restoreFromSong({ inference_steps: 8, shift: 1 })).toMatchObject({ inference_steps: 8, shift: 1 });
  expect(restoreFromSong({ ace: { shift: 1, guidance_scale: 1.5 } })).toMatchObject({ shift: 1, guidance_scale: 1.5 });
  expect(restoreShift({ ace: { shift: 1 } })).toBe(1);
});

it("keeps an explicit non-default twelve-step job and posts shift 1", () => {
  expect(validate(NON_DEFAULT_REGRESSION)).toBeUndefined();
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    inference_steps: 12, guidance_scale: 1.5, shift: 1, lm_temperature: 0.65, lm_cfg_scale: 2.5, keep_caption: true,
  });
  expect(effective(NON_DEFAULT_REGRESSION).inference_steps).toBe(12);
  expect(effective(NON_DEFAULT_REGRESSION).shift).toBe(1);
  expect(validate({ inference_steps: 201 })).toBe("ace_turbo_shift1_invalid_steps");
  expect(validate({ inference_steps: 8, guidance_scale: 16 })).toBe("ace_turbo_shift1_invalid_guidance");
  expect(validate({ inference_steps: 8, shift: 6 })).toBe("ace_turbo_shift1_invalid_shift");
});

it("drops merge-only fields when leaving the family", () => {
  const previous = { ...requestFromEditor(NON_DEFAULT_REGRESSION), inference_steps: 12 };
  const kept = compatibleOnModelChange(previous, "acestep-v15-turbo-shift1-Q8_0.gguf");
  expect(kept.shift).toBe(1);
  expect(kept.inference_steps).toBe(12);
  const next = compatibleOnModelChange({ ...previous, ace: { shift: 1, solver: "euler" } }, "acestep-v15-sft-Q8_0.gguf");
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

it("exposes shift, guidance and LM CFG under advanced and restores model defaults", () => {
  const updates: Array<Record<string, unknown>> = [];
  render(
    <I18nProvider>
      <AceTurboShift1Fields values={NON_DEFAULT_REGRESSION} update={patch => updates.push(patch)} />
    </I18nProvider>,
  );
  expect((screen.getByRole("slider", { name: "Shift" }) as HTMLInputElement).value).toBe("1");
  expect((screen.getByRole("slider", { name: "Guidance" }) as HTMLInputElement).value).toBe("1.5");
  expect((screen.getByRole("slider", { name: "LM CFG" }) as HTMLInputElement).value).toBe("2.5");
  fireEvent.click(screen.getByRole("button", { name: "Model default" }));
  expect(updates.at(-1)).toMatchObject({ ...defaults(), restoreModelDefaults: true, shift: 1, guidance_scale: 1, lm_cfg_scale: 2 });
});
