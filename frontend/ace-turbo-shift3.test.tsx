// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { I18nProvider } from "./react/i18n";
import { AceTurboShift3Fields } from "./ace-turbo-shift3-fields";
import catalog from "../models/catalog.json";
import {
  compatibleOnModelChange,
  DEFAULT_INFERENCE_STEPS,
  DEFAULT_SHIFT,
  defaults,
  effective,
  FILES,
  FAMILY,
  matches,
  NON_DEFAULT_REGRESSION,
  precision,
  PRECISIONS,
  requestFromEditor,
  restoreFromSong,
  validate,
} from "./ace-turbo-shift3";

afterEach(() => cleanup());

it("recognizes every catalog precision and rejects sibling turbo families", () => {
  expect(FAMILY).toBe("acestep-v15-turbo-shift3");
  expect(PRECISIONS).toEqual(["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
  const pinned = catalog.models.filter(model => model.family === FAMILY);
  expect(pinned.map(model => model.file)).toEqual([...FILES]);
  for (const model of pinned) {
    expect(matches(model.file)).toBe(true);
    expect(precision(model.file)).toBe(model.precision);
    expect(model.recommended_steps).toBe(8);
  }
  expect(catalog.expert_families).toContain(FAMILY);
  expect(matches("acestep-v15-turbo-Q8_0.gguf")).toBe(false);
  expect(matches("acestep-v15-turbo-shift1-Q8_0.gguf")).toBe(false);
  expect(precision("acestep-v15-turbo-shift1-Q8_0.gguf")).toBeUndefined();
});

it("restores old jobs with turbo-shift3 engine defaults and keeps stored non-defaults", () => {
  expect(restoreFromSong({})).toEqual(defaults());
  expect(restoreFromSong({ inference_steps: 0 })).toMatchObject({
    inference_steps: DEFAULT_INFERENCE_STEPS,
    shift: DEFAULT_SHIFT,
    guidance_scale: 1,
  });
  expect(restoreFromSong({ inference_steps: 8, lm_temperature: 1.2, keep_caption: true })).toMatchObject({
    inference_steps: 8,
    shift: 3,
    lm_temperature: 1.2,
    use_cot_caption: false,
  });
  expect(effective(NON_DEFAULT_REGRESSION)).toMatchObject({
    inference_steps: 12,
    shift: 4,
    guidance_scale: 1.5,
    lm_cfg_scale: 2.5,
    lm_temperature: 0.65,
    use_cot_caption: false,
  });
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    inference_steps: 12,
    shift: 4,
    keep_caption: true,
  });
});

it("rejects invalid shift3 combinations without rewriting the request", () => {
  expect(validate({ inference_steps: 12, shift: 4 })).toBeUndefined();
  expect(validate({ inference_steps: 201 })).toBe("ace_turbo_shift3_invalid_steps");
  expect(validate({ inference_steps: 8, shift: 5.1 })).toBe("ace_turbo_shift3_invalid_shift");
  expect(validate({ inference_steps: 8, guidance_scale: -0.1 })).toBe("ace_turbo_shift3_invalid_guidance");
});

it("drops family-only fields when switching away and keeps them inside the family", () => {
  const previous = { ...requestFromEditor(NON_DEFAULT_REGRESSION), inference_steps: 12 };
  const kept = compatibleOnModelChange(previous, "acestep-v15-turbo-shift3-Q8_0.gguf");
  expect(kept.shift).toBe(4);
  expect(kept.inference_steps).toBe(12);
  const dropped = compatibleOnModelChange(previous, "acestep-v15-sft-Q8_0.gguf");
  expect(dropped.shift).toBeUndefined();
  expect(dropped.guidance_scale).toBeUndefined();
  expect(dropped.inference_steps).toBe(12);
});

it("exposes shift, guidance and LM CFG under advanced and restores model defaults", () => {
  const updates: Array<Record<string, unknown>> = [];
  render(
    <I18nProvider>
      <AceTurboShift3Fields values={NON_DEFAULT_REGRESSION} update={patch => updates.push(patch)} />
    </I18nProvider>,
  );
  expect((screen.getByRole("slider", { name: "Shift" }) as HTMLInputElement).value).toBe("4");
  expect((screen.getByRole("slider", { name: "Guidance" }) as HTMLInputElement).value).toBe("1.5");
  expect((screen.getByRole("slider", { name: "LM CFG" }) as HTMLInputElement).value).toBe("2.5");
  fireEvent.click(screen.getByRole("button", { name: "Model default" }));
  expect(updates.at(-1)).toMatchObject({ ...defaults(), restoreModelDefaults: true, shift: 3, guidance_scale: 1, lm_cfg_scale: 2 });
});
