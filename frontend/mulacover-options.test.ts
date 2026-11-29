import { expect, it } from "vitest";
import {
  DEFAULT_CODEC_GUIDANCE_SCALE,
  DEFAULT_GUIDANCE_SCALE,
  DEFAULT_NUM_INFERENCE_STEPS,
  DEFAULT_TEMPERATURE,
  DEFAULT_TOP_K,
  FILES,
  NON_DEFAULT_REGRESSION,
  PRECISIONS,
  SYNTHESIS,
  compatibleOnModelChange,
  defaults,
  durationBounds,
  effective,
  errorText,
  matches,
  matchesSelection,
  precision,
  requestFromEditor,
  restoreFromSong,
  runnerRequestOptions,
  validate,
} from "./mulacover-options";

it("recognizes both pinned precisions and rejects sibling families", () => {
  expect(PRECISIONS).toEqual(["Q8_0", "F16"]);
  expect(FILES).toHaveLength(PRECISIONS.length);
  expect(matches(SYNTHESIS.Q8_0)).toBe(true);
  expect(matches(SYNTHESIS.F16)).toBe(true);
  expect(precision(SYNTHESIS.Q8_0)).toBe("Q8_0");
  expect(precision(SYNTHESIS.F16)).toBe("F16");
  expect(matchesSelection({ provider: "mulacover", synthesis: SYNTHESIS.Q8_0, language: "" })).toBe(true);
  expect(matches("heartmula-oss-3b-q8_0")).toBe(false);
});

it("uses the pinned audio.cpp defaults for missing or sentinel values", () => {
  expect(defaults()).toMatchObject({
    reference_mode: "audio",
    temperature: DEFAULT_TEMPERATURE,
    top_k: DEFAULT_TOP_K,
    guidance_scale: DEFAULT_GUIDANCE_SCALE,
    num_inference_steps: DEFAULT_NUM_INFERENCE_STEPS,
    codec_guidance_scale: DEFAULT_CODEC_GUIDANCE_SCALE,
  });
  expect(effective({})).toMatchObject({ temperature: 1, top_k: 250, num_inference_steps: 10 });
  expect(restoreFromSong({})).toMatchObject({ temperature: 1, guidance_scale: 1.5 });
  expect(restoreFromSong({ inference_steps: 20, cfg_scale: 2.25 })).toMatchObject({
    num_inference_steps: 20, guidance_scale: 2.25,
  });
  expect(durationBounds()).toEqual({ min: 10, max: 180 });
});

it("keeps an explicit non-default through editor mapping and rejects out-of-range values", () => {
  expect(validate(NON_DEFAULT_REGRESSION)).toBeUndefined();
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    mulacover: { temperature: 0.7, num_inference_steps: 20, top_k: 250 },
  });
  expect(effective(NON_DEFAULT_REGRESSION).temperature).toBe(0.7);
  expect(runnerRequestOptions(effective(NON_DEFAULT_REGRESSION))).toContain("temperature=0.7");
  expect(runnerRequestOptions(effective(NON_DEFAULT_REGRESSION))).toContain("num_inference_steps=20");
  expect(validate({ temperature: 0 })).toBe("mulacover_invalid_temperature");
  expect(errorText("mulacover_invalid_temperature")).toMatch(/Temperature/);
  expect(validate({ num_inference_steps: 201 })).toBe("mulacover_invalid_steps");
  expect(validate({ melody_file: "melody.mid" })).toBe("mulacover_midi_requires_melody_and_chords");
  expect(validate({ melody_file: "melody.mid", chord_file: "chords.mid" }, true)).toBe("mulacover_midi_exclusive");
});

it("restores a historical job as-is and drops remix fields when leaving the family", () => {
  const saved = restoreFromSong({
    mulacover: { temperature: 0.7, num_inference_steps: 20 },
    model_selection: { provider: "mulacover", synthesis: SYNTHESIS.Q8_0, language: "" },
  });
  expect(saved.temperature).toBe(0.7);
  expect(saved.num_inference_steps).toBe(20);
  const next = compatibleOnModelChange({ mulacover: { temperature: 0.7 } }, "heartmula-oss-3b-q8_0");
  expect(next.mulacover).toBeUndefined();
});
