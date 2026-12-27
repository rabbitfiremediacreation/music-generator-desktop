import { expect, it } from "vitest";
import type { Song } from "../types";
import { hasSheetScore, scoreModel } from "./sheet-score";

const song = (provider: string, result_meta: Song["result_meta"]) =>
  ({ engine: provider, params: { model_selection: { provider, synthesis: "model", language: "" } }, result_meta }) as Song;

it("offers sheets for the models that write a score, and names them", () => {
  expect(hasSheetScore(song("ace-music-flash", { flash: { score: "X:1" } }))).toBe(true);
  expect(hasSheetScore(song("yue2", { planned_score: "X:1" }))).toBe(true);
  expect(hasSheetScore(song("yue2", { abc: "X:1" }))).toBe(true);
  expect(scoreModel(song("ace-music-flash", null))).toBe("ACE Music v1 Flash");
  expect(scoreModel(song("yue2", null))).toBe("YuE2 3B");
});

it("names the other model when a song follows its score", () => {
  const origin = { model_selection: { provider: "ace-music-flash", synthesis: "model", language: "" } };
  const follower = song("yue2", { abc: "X:1" });
  expect(scoreModel({ ...follower, params: { ...follower.params, score_origin: origin } })).toBe("ACE Music v1 Flash");
  expect(scoreModel({ ...follower, params: { ...follower.params, remix: { origin: { engine: "yue2", score: origin } } } } as Song)).toBe("ACE Music v1 Flash");
});

it("offers none without a score or for other models", () => {
  expect(hasSheetScore(song("ace-music-flash", { flash: { score: null } }))).toBe(false);
  expect(hasSheetScore(song("yue2", { planned_score: " " }))).toBe(false);
  expect(hasSheetScore(song("yue2", null))).toBe(false);
  expect(hasSheetScore(song("ace-step", { abc: "X:1" }))).toBe(false);
});
