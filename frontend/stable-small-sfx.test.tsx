// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, expect, it } from "vitest";
import { I18nProvider } from "./react/i18n";
import { StableSmallSfxFields } from "./stable-small-sfx-fields";
import {
  DEFAULT_DURATION,
  DEFAULT_GUIDANCE,
  DEFAULT_SAMPLER_MODE,
  DEFAULT_STEPS,
  FILES,
  NON_DEFAULT_REGRESSION,
  PRECISIONS,
  SYNTHESIS,
  clampDuration,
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
} from "./stable-small-sfx";

afterEach(() => cleanup());

it("recognizes every published Small SFX GGUF and rejects music and medium siblings", () => {
  expect(PRECISIONS).toEqual(["Q8_0", "F16"]);
  expect(FILES).toHaveLength(PRECISIONS.length);
  for (const [file, synthesis] of FILES.map((item, index) => [item, SYNTHESIS[index]] as const)) {
    expect(matches(file)).toBe(true);
    expect(matches(synthesis)).toBe(true);
    expect(precision(file)).toBe(file.includes("q8_0") ? "Q8_0" : "F16");
    expect(matchesSelection({ provider: "stable-audio-3", synthesis, language: "" })).toBe(true);
  }
  expect(matches("stable-audio-3-small-music-q8_0")).toBe(false);
  expect(matches("stable-audio-3-medium-f16")).toBe(false);
  expect(matchesSelection({ provider: "stable-audio-3", synthesis: "stable-audio-3-small-music", language: "" })).toBe(false);
});

it("uses the pinned SFX defaults for missing or sentinel values", () => {
  expect(defaults()).toMatchObject({
    duration: DEFAULT_DURATION,
    inference_steps: DEFAULT_STEPS,
    guidance_scale: DEFAULT_GUIDANCE,
    sampler_mode: DEFAULT_SAMPLER_MODE,
    audio_task: "sfx",
    session_mode: "offline",
  });
  expect(effectiveSteps(0)).toBe(8);
  expect(effectiveSteps(undefined)).toBe(8);
  expect(effective({ duration: 8, inference_steps: 0 })).toMatchObject({
    inference_steps: 8, guidance_scale: 1, sampler_mode: "pingpong",
  });
  expect(restoreFromSong({ inference_steps: 0, duration: 8 })).toMatchObject({
    inference_steps: 8, guidance_scale: 1, sampler_mode: "pingpong",
  });
  expect(clampDuration(90)).toBe(10);
  expect(clampDuration(3)).toBe(5);
  expect(durationBounds()).toEqual({ min: 5, max: 10 });
});

it("keeps an explicit non-default through editor mapping and rejects out-of-range values", () => {
  expect(validate(NON_DEFAULT_REGRESSION)).toBeUndefined();
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    duration: 7, inference_steps: 12, cfg_scale: 4.5, guidance_scale: 4.5, sampler_mode: "euler",
  });
  expect(effective(NON_DEFAULT_REGRESSION).inference_steps).toBe(12);
  expect(validate({ duration: 11, inference_steps: 8 })).toBe("stable_small_sfx_invalid_duration");
  expect(validate({ duration: 7, inference_steps: 201 })).toBe("stable_small_sfx_invalid_steps");
  expect(validate({ duration: 7, inference_steps: 8, guidance_scale: 16 })).toBe("stable_small_sfx_invalid_guidance");
});

it("restores a historical 8-step SFX job as-is and drops SFX-only fields when leaving the family", () => {
  const saved = restoreFromSong({
    duration: 7, inference_steps: 8, cfg_scale: 4.5, sampler_mode: "euler",
    model_selection: { provider: "stable-audio-3", synthesis: SYNTHESIS[1], language: "" },
  });
  expect(saved.inference_steps).toBe(8);
  expect(saved.guidance_scale).toBe(4.5);
  expect(saved.sampler_mode).toBe("euler");
  const next = compatibleOnModelChange(
    { inference_steps: 12, cfg_scale: 4.5, sampler_mode: "euler" as const },
    "stable-audio-3-small-music-q8_0",
  );
  expect(next.inference_steps).toBe(12);
  expect(next.cfg_scale).toBeUndefined();
  expect(next.sampler_mode).toBeUndefined();
});

it("lets the editor change guidance and sampler away from the SFX default", () => {
  function Harness() {
    const [values, setValues] = useState({ ...NON_DEFAULT_REGRESSION });
    return <StableSmallSfxFields values={values} update={patch => setValues(current => ({ ...current, ...patch }))} />;
  }
  render(<I18nProvider><Harness /></I18nProvider>);
  const guidance = screen.getByRole("slider", { name: "Guidance" }) as HTMLInputElement;
  expect(guidance.value).toBe("4.5");
  fireEvent.change(guidance, { target: { value: "1" } });
  expect(guidance.value).toBe("1");
  expect((screen.getByRole("combobox", { name: "Sampler" }) as HTMLSelectElement).value).toBe("euler");
  fireEvent.click(screen.getByRole("button", { name: "Model default" }));
  expect((screen.getByRole("slider", { name: "Guidance" }) as HTMLInputElement).value).toBe(String(DEFAULT_GUIDANCE));
  expect((screen.getByRole("slider", { name: "Steps" }) as HTMLInputElement).value).toBe(String(DEFAULT_STEPS));
  expect((screen.getByRole("combobox", { name: "Sampler" }) as HTMLSelectElement).value).toBe(DEFAULT_SAMPLER_MODE);
});
