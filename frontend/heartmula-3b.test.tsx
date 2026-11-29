// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { I18nProvider } from "./react/i18n";
import { HeartMuLa3BFields } from "./heartmula-3b-fields";
import {
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_MEM_SAVER,
  DEFAULT_NUM_INFERENCE_STEPS,
  DEFAULT_TEMPERATURE,
  DEFAULT_TOP_K,
  FILES,
  LEGACY_MAX_DURATION,
  MAX_DURATION,
  MIN_DURATION,
  NON_DEFAULT_REGRESSION,
  PRECISIONS,
  RUNNER_DEFAULT_DURATION,
  RUNNER_DEFAULT_MEM_SAVER,
  SYNTHESIS,
  WEIGHTS_REVISION,
  compatibleOnModelChange,
  defaults,
  durationBounds,
  effective,
  matches,
  matchesSelection,
  precision,
  requestFromEditor,
  restoreFromSong,
  runnerRequestOptions,
  validate,
} from "./heartmula-3b";

afterEach(() => cleanup());

it("recognizes both published 3B GGUF packages and rejects Happy New Year", () => {
  expect(PRECISIONS).toEqual(["Q8_0", "F16"]);
  expect(FILES).toHaveLength(PRECISIONS.length);
  expect(matches(SYNTHESIS.Q8_0)).toBe(true);
  expect(matches(SYNTHESIS.F16)).toBe(true);
  expect(precision(SYNTHESIS.Q8_0)).toBe("Q8_0");
  expect(precision(SYNTHESIS.F16)).toBe("F16");
  expect(matchesSelection({ provider: "heartmula", synthesis: SYNTHESIS.Q8_0, language: "" })).toBe(true);
  expect(matches("heartmula-oss-3b-hny")).toBe(false);
  expect(matches("heartmula-oss-3b-hny-q8_0")).toBe(false);
  expect(matchesSelection({ provider: "heartmula", synthesis: "heartmula-oss-3b-hny", language: "" })).toBe(false);
  expect(WEIGHTS_REVISION).toHaveLength(40);
});

it("uses the pinned audio.cpp request defaults and the legacy mem_saver override", () => {
  expect(defaults()).toMatchObject({
    temperature: DEFAULT_TEMPERATURE,
    top_k: DEFAULT_TOP_K,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    num_inference_steps: DEFAULT_NUM_INFERENCE_STEPS,
    infinite_mode: false,
    mem_saver: DEFAULT_MEM_SAVER,
  });
  expect(DEFAULT_MEM_SAVER).not.toBe(RUNNER_DEFAULT_MEM_SAVER);
  expect(durationBounds()).toEqual({ min: MIN_DURATION, max: MAX_DURATION });
  expect(LEGACY_MAX_DURATION).toBe(30);
  expect(RUNNER_DEFAULT_DURATION).toBe(120);
  expect(restoreFromSong({})).toEqual(defaults());
  expect(restoreFromSong({ heartmula: { temperature: 0.8 } }).temperature).toBe(0.8);
  expect(restoreFromSong({ heartmula: { temperature: 0.8 } }).top_k).toBe(50);
});

it("keeps an explicit non-default temperature through editor mapping to the runner", () => {
  expect(validate(NON_DEFAULT_REGRESSION)).toBeUndefined();
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    heartmula: { temperature: 0.8, top_k: 50, guidance_scale: 1.5, num_inference_steps: 10 },
  });
  expect(effective(NON_DEFAULT_REGRESSION).temperature).toBe(0.8);
  expect(runnerRequestOptions(effective(NON_DEFAULT_REGRESSION))).toContain("temperature=0.8");
  expect(runnerRequestOptions(defaults())).toContain("temperature=1");
  expect(validate({ temperature: 0 })).toBe("heartmula_3b_invalid_temperature");
  expect(validate({ top_k: 0 })).toBe("heartmula_3b_invalid_top_k");
  expect(validate({ num_inference_steps: 201 })).toBe("heartmula_3b_invalid_steps");
});

it("keeps sampling when switching 3B precision and drops it when leaving the family", () => {
  const saved = restoreFromSong({
    heartmula: { temperature: 0.8 },
    model_selection: { provider: "heartmula", synthesis: SYNTHESIS.Q8_0, language: "" },
  });
  expect(saved.temperature).toBe(0.8);
  const next = compatibleOnModelChange(
    { heartmula: { temperature: 0.8 }, lyrics: "keep" },
    SYNTHESIS.F16,
  );
  expect(next.heartmula?.temperature).toBe(0.8);
  const left = compatibleOnModelChange({ heartmula: { temperature: 0.8 }, lyrics: "keep" }, "heartmula-oss-3b-hny");
  expect(left.heartmula).toBeUndefined();
  expect(left.lyrics).toBe("keep");
});

it("lets the editor change temperature away from the pinned default", () => {
  const values = { ...defaults(), restoreModelDefaults: false };
  const seen: number[] = [];
  render(
    <I18nProvider>
      <HeartMuLa3BFields values={values} update={patch => { if (patch.temperature != null) seen.push(patch.temperature); }} />
    </I18nProvider>,
  );
  const temperature = screen.getByRole<HTMLInputElement>("slider", { name: "Temperature" });
  expect(temperature.value).toBe(String(DEFAULT_TEMPERATURE));
  fireEvent.change(temperature, { target: { value: "0.8" } });
  expect(seen.at(-1)).toBe(0.8);
  fireEvent.click(screen.getByRole("button", { name: "Model default" }));
  expect(screen.getByRole<HTMLInputElement>("slider", { name: "Top-k" }).value).toBe(String(DEFAULT_TOP_K));
});
