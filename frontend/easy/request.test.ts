import { expect, it } from "vitest";
import { ACE_STEP_ABILITIES } from "../generation-limits";
import { DEFAULT_PREFERENCES } from "../react/generation/form-state";
import { standard } from "../react/setup/fixtures";
import { easyRequest, type EasyDraft } from "./request";

const draft: EasyDraft = { prompt: "A night drive", style: "synthwave", duration: 120, vocals: true, lyrics: "", variants: 1 };
const defaults = { ...DEFAULT_PREFERENCES, inference_steps: 42, variants: 4 };
const request = (patch: Partial<EasyDraft> = {}, abilities = ACE_STEP_ABILITIES, language = "de") =>
  easyRequest({ ...draft, ...patch }, { selection: standard, abilities, defaults, language });

it("asks for one song with the recommended values of the selected model", () => {
  expect(request()).toMatchObject({
    model_selection: standard, prompt: "A night drive", style: "synthwave", duration: 120,
    variants: 1, seed: -1, inference_steps: 42, instrumental: false, lyrics: "",
  });
});

it("lets the model write lyrics in the interface language", () => {
  expect(request()).toMatchObject({ lyrics: "", vocal_language: "de" });
});

it("sends own lyrics without forcing a language", () => {
  expect(request({ lyrics: "[Verse]\nHello" })).toMatchObject({ lyrics: "[Verse]\nHello", vocal_language: "" });
});

it("drops lyrics as soon as vocals are off", () => {
  expect(request({ vocals: false, lyrics: "[Verse]\nHello" })).toMatchObject({ instrumental: true, lyrics: "", vocal_language: "" });
});

it("keeps the length within the limits of the model", () => {
  expect(request({}, { ...ACE_STEP_ABILITIES, max_duration: 90 }).duration).toBe(90);
});

it("always sings with a model that cannot make instrumentals", () => {
  expect(request({ vocals: false }, { ...ACE_STEP_ABILITIES, instrumental: false }).instrumental).toBe(false);
});
