import { expect, it } from "vitest";
import { planArrangement, arrangedSong } from "./arrangement";
import { flashText } from "./messages";
import { flashOptionsProblem, flashRequest, reusedFlashOptions } from "./options";
import { convertSteps, formLevels, levelSteps, qualityName, rerenderLevels } from "./quality";
import { changedSampling, CREATIVITY_MARKS, creativityOf, samplingDefaults, samplingRanges, samplingStages, samplingValues, withCreativity, withSampling } from "./sampling";
import { flashSong } from "./test-support";
import type { FlashOptions } from "./types";
import { flashVersion } from "./versions";

it("sends model settings only where they change something", () => {
  expect(flashRequest({ sampling: { music: { top_k: 100 }, plan: {} }, score_octaves: 1, plan_caption: " ", plan_caption_prompt: true }, false)).toBeUndefined();
  const settings: FlashOptions = {
    score: "K:C\nC|", score_octaves: -1, plan_caption: "warm jazz", plan_caption_prompt: true,
    sampling: { abc: { temperature: 0.5 } }, sampler: "ab3", redo: 32,
  };
  expect(flashRequest(settings, false)).toEqual(settings);
  expect(flashRequest({ redo: 32, streaming: false }, false)).toEqual({ streaming: false });
});

it("refuses descriptions the model cannot use", () => {
  for (const plan_caption of [undefined, "", "warm jazz", "none of it", "ä".repeat(2048)]) expect(flashOptionsProblem({ plan_caption })).toBeUndefined();
  for (const plan_caption of ["N/A", " none ", "a </think>", "<|im_end|>", "ä".repeat(2049)]) {
    expect(flashOptionsProblem({ plan_caption })).toBe("flash_invalid_plan_caption");
  }
});

it("keeps the model's own sampling in the middle of the creativity scale", () => {
  expect(withCreativity(undefined, 0)).toBeUndefined();
  expect(creativityOf(undefined)).toBe(0);
  expect(withCreativity({ music: { top_k: 50 } }, 2)).toEqual({ plan: { temperature: 1.2 }, abc: { temperature: 0.84 }, music: { top_k: 50, temperature: 1.2 } });
  for (let mark = -CREATIVITY_MARKS; mark <= CREATIVITY_MARKS; mark++) {
    const sampling = withCreativity(undefined, mark);
    expect(creativityOf(sampling)).toBe(mark);
    for (const stage of samplingStages) {
      const { min, max } = samplingRanges.temperature, value = sampling?.[stage]?.temperature ?? samplingDefaults[stage].temperature;
      expect(value >= min && value <= max).toBe(true);
    }
  }
  expect(creativityOf({ music: { temperature: 1.1 } })).toBeUndefined();
});

it("drops a value again once it equals the model's own", () => {
  const changed = withSampling(undefined, "abc", { window: 20 });
  expect(changed).toEqual({ abc: { window: 20 } });
  expect(withSampling(changed, "abc", { window: 100 })).toBeUndefined();
  for (const stage of samplingStages) for (const name of samplingValues) {
    const { min, max } = samplingRanges[name], value = samplingDefaults[stage][name];
    expect(value >= min && value <= max).toBe(true);
  }
  expect(changedSampling({ plan: samplingDefaults.plan })).toBeUndefined();
});

it("computes every level equally often with each method", () => {
  expect(formLevels.map(level => levelSteps(level))).toEqual([8, 16, 24, 32]);
  expect(formLevels.map(level => levelSteps(level, "euler"))).toEqual([16, 32, 48, 64]);
  expect(formLevels.map(level => levelSteps(level, "ab3"))).toEqual([15, 31, 47, 63]);
  expect(rerenderLevels.map(level => levelSteps(level, "ab3"))).toEqual([31, 47, 63, 100]);
  for (const level of formLevels) {
    expect(convertSteps(levelSteps(level, "euler"), "euler", "ab3")).toBe(levelSteps(level, "ab3"));
    expect(convertSteps(levelSteps(level, "ab3"), "ab3")).toBe(levelSteps(level));
  }
  expect(convertSteps(1, "euler", "ab3")).toBe(1);
  const text = flashText("en");
  expect([qualityName(16, text), qualityName(16, text, "euler"), qualityName(16, text, "ab3")]).toEqual(["Standard", "Fast", "16 steps"]);
});

it("takes the settings into new versions without moving a score twice", () => {
  const flash: FlashOptions = {
    score: "X:1\nK:C\nCDEF|", score_semitones: 2, score_octaves: 1, plan_caption: "old style", plan_caption_prompt: true,
    sampler: "euler", redo: 12, sampling: { music: { top_k: 50 } },
  };
  const song = flashSong({ params: { ...flashSong().params, flash }, result_meta: { duration: 60, flash: { score: "X:1\nK:D\nDEFG|" } } });
  expect(reusedFlashOptions(song)).toEqual(flash);
  expect(reusedFlashOptions(song, true)).toMatchObject({ score: "X:1\nK:D\nDEFG|", score_semitones: undefined, score_octaves: undefined, sampler: "euler" });
  expect(flashVersion(song, "style", "en").params.flash).toMatchObject({ plan_caption: undefined, plan_caption_prompt: undefined, sampler: "euler", redo: 12 });
  expect(flashVersion(song, "lyrics", "en").params.flash).toMatchObject({ plan_caption: "old style", sampling: flash.sampling });
  const parts = [{ name: "Verse", seconds: 60 }];
  const arranged = arrangedSong(song, "K:C\nC|", planArrangement(song, parts, [0]), "en");
  expect(arranged.params.flash).toMatchObject({ plan_caption: "old style", plan_caption_prompt: true, score: "K:C\nC|" });
});
