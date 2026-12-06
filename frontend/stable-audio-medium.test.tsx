// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, expect, it } from "vitest";
import { I18nProvider } from "./react/i18n";
import { StableAudioMediumFields } from "./stable-audio-medium-fields";
import {
  CHECKPOINT_REVISION,
  DEFAULT_APG_SCALE,
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_INFERENCE_STEPS,
  DEFAULT_SAMPLER_MODE,
  GGUF_REVISION,
  MAX_DURATION,
  MIN_DURATION,
  NON_DEFAULT_REGRESSION,
  PRECISIONS,
  RUNTIME_REVISION,
  SYNTHESIS,
  compatibleOnModelChange,
  defaults,
  durationBounds,
  effective,
  effectiveSteps,
  matches,
  matchesSelection,
  precision,
  requestFromEditor,
  restoreFromSong,
  validate,
} from "./stable-audio-medium";

afterEach(() => cleanup());

it("recognizes every pinned Medium precision and rejects Small Music and SFX", () => {
  expect(PRECISIONS).toEqual(["Safetensors", "Q8_0", "F16"]);
  expect(RUNTIME_REVISION).toHaveLength(40);
  expect(CHECKPOINT_REVISION).toHaveLength(40);
  expect(GGUF_REVISION).toHaveLength(40);
  expect(matches(SYNTHESIS.native)).toBe(true);
  expect(matches(SYNTHESIS.q8_0)).toBe(true);
  expect(precision(SYNTHESIS.f16)).toBe("F16");
  expect(matchesSelection({ provider: "stable-audio-3", synthesis: `models/${SYNTHESIS.q8_0}`, language: "" })).toBe(true);
  expect(matches("stable-audio-3-small-music")).toBe(false);
  expect(matches("stable-audio-3-small-sfx-q8_0")).toBe(false);
  expect(matchesSelection({ provider: "ace-step", synthesis: SYNTHESIS.native, language: "" })).toBe(false);
});

it("uses the pinned audio.cpp autos for missing or sentinel values", () => {
  expect(defaults()).toMatchObject({
    duration: 120,
    inference_steps: DEFAULT_INFERENCE_STEPS,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    apg_scale: DEFAULT_APG_SCALE,
    sampler_mode: DEFAULT_SAMPLER_MODE,
    audio_input_kind: "",
  });
  expect(effectiveSteps(0)).toBe(8);
  expect(effectiveSteps(undefined)).toBe(8);
  expect(restoreFromSong({})).toMatchObject({ inference_steps: 8, guidance_scale: 1, apg_scale: 1 });
  expect(restoreFromSong({ duration: 12.34567, inference_steps: 0 })).toMatchObject({
    duration: 12.34567, inference_steps: 8,
  });
  expect(durationBounds()).toEqual({ min: MIN_DURATION, max: MAX_DURATION });
});

it("keeps an explicit non-default through editor mapping and rejects out-of-range values", () => {
  expect(validate(NON_DEFAULT_REGRESSION)).toBeUndefined();
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    duration: 45, inference_steps: 16, seed: 7,
    stable_audio: { guidance_scale: 2, apg_scale: 1.5, sampler_mode: "euler" },
  });
  expect(effective(requestFromEditor(NON_DEFAULT_REGRESSION)).inference_steps).toBe(16);
  expect(validate({ inference_steps: 201 })).toBe("stable_audio_medium_invalid_steps");
  expect(validate({ inference_steps: 8, duration: 380.01 })).toBe("stable_audio_medium_invalid_duration");
  expect(validate({ inference_steps: 8, duration: 4.99 })).toBe("stable_audio_medium_invalid_duration");
  expect(validate({ inference_steps: 8, duration: 900 })).toBe("stable_audio_medium_invalid_duration");
  expect(validate({ inference_steps: 8, guidance_scale: 21 })).toBe("stable_audio_medium_invalid_guidance");
});

it("restores a historical 8-step job as-is and drops Medium fields when leaving the family", () => {
  const saved = restoreFromSong({
    duration: 45, inference_steps: 16, guidance_scale: 2,
    model_selection: { provider: "stable-audio-3", synthesis: SYNTHESIS.native, language: "" },
  });
  expect(saved.inference_steps).toBe(16);
  expect(saved.guidance_scale).toBe(2);
  const next = compatibleOnModelChange({ inference_steps: 16, guidance_scale: 2, apg_scale: 1.5 }, "stable-audio-3-small-music");
  expect(next.inference_steps).toBe(16);
  expect(next.guidance_scale).toBeUndefined();
  expect(next.apg_scale).toBeUndefined();
  expect(next.stable_audio).toBeUndefined();
});

it("lets the editor change steps away from the pinned eight-step default", () => {
  function Harness() {
    const [values, setValues] = useState({ ...NON_DEFAULT_REGRESSION });
    return <StableAudioMediumFields values={values} update={patch => setValues(current => ({ ...current, ...patch }))} />;
  }
  render(<I18nProvider><Harness /></I18nProvider>);
  const steps = screen.getByRole("slider", { name: "Steps" }) as HTMLInputElement;
  expect(steps.value).toBe("16");
  fireEvent.change(steps, { target: { value: "8" } });
  expect(steps.value).toBe("8");
  fireEvent.click(screen.getByRole("button", { name: "Model default" }));
  expect((screen.getByRole("slider", { name: "Steps" }) as HTMLInputElement).value).toBe(String(DEFAULT_INFERENCE_STEPS));
  expect((screen.getByRole("slider", { name: "Guidance" }) as HTMLInputElement).value).toBe(String(DEFAULT_GUIDANCE_SCALE));
  expect((screen.getByRole("slider", { name: "APG" }) as HTMLInputElement).value).toBe(String(DEFAULT_APG_SCALE));
});
