import { expect, it } from "vitest";
import { flashSong } from "../flash/test-support";
import type { ModelSelection, Song } from "../types";
import { rerecordTexts } from "./messages";
import { LANGS } from "../locales";
import { rerecording, scoreTransfer, transferProblem } from "./transfer";

const score = "X:1\nK:C\nCDEF|";
const yue2: ModelSelection = { provider: "yue2", synthesis: "yue2/YuE2-3B-Q8_0.gguf", language: "" };
const flash: ModelSelection = { provider: "ace-music-flash", synthesis: "ace-music-flash-mlx-4bit", language: "" };
const sung = (patch: Partial<Song> = {}) => flashSong({
  lyrics: "[Verse]\nWords", result_meta: { duration: 41.2, duration_source: "wav", flash: { score, plan: { duration: 42.5 } } },
  params: { model_selection: flash, prompt: "calm piano", style: "folk", lyrics: "[Verse]\nWords", instrumental: false, duration: 600, seed: 7, variants: 4,
    inference_steps: 40, cfg_scale: 3, flash: { bpm: 90, score: "K:D\nA|" } }, ...patch,
});
const yue2Song = (patch: Partial<Song> = {}) => flashSong({
  engine: "yue2", params: { model_selection: yue2, style: "lofi", lyrics: "", instrumental: true, duration: 120, yue2: { steps: 16 } },
  result_meta: { duration: 61.3, duration_source: "wav", abc: score }, ...patch,
});

it("hands a Flash song to YuE2 with its music and without its settings", () => {
  const song = sung(), before = structuredClone(song);
  const next = rerecording(scoreTransfer(song)!, yue2);
  expect(next).toMatchObject({ title: "Harbour (YuE2 3B)", engine: "yue2", result_meta: null });
  expect(next.params).toEqual({
    model_selection: yue2, prompt: "", style: "folk, calm piano", lyrics: "[Verse]\nWords", instrumental: false,
    duration: 43, seed: -1, variants: 1, yue2: { abc: score, cot: "full", source_song_id: "song" },
  });
  expect(song).toEqual(before);
});

it("hands a YuE2 song to Flash with the length of its recording", () => {
  const next = rerecording(scoreTransfer(yue2Song())!, flash);
  expect(next).toMatchObject({ title: "Harbour (ACE Music v1 Flash)", engine: "ace-music-flash", result_meta: null });
  expect(next.params).toEqual({
    model_selection: flash, prompt: "", style: "lofi", lyrics: "[Instrumental]", instrumental: true,
    duration: 62, seed: -1, variants: 1, flash: { score, source_song_id: "song" },
  });
});

it("hands on the score YuE2 planned for a sung song", () => {
  const song = yue2Song({ result_meta: { duration: 33, duration_source: "wav", planned_score: score } });
  expect(scoreTransfer(song)?.score).toBe(score);
});

it("uses the caption of a song without a saved description", () => {
  const song = sung({ params: { model_selection: flash, instrumental: false } });
  expect(rerecording(scoreTransfer(song)!, yue2).params.style).toBe("calm piano");
});

it.each<[string, Song]>([
  ["an unfinished song", sung({ status: "running" })],
  ["a Flash song without a score", sung({ result_meta: { flash: { score: null } } })],
  ["a YuE2 song without a score", yue2Song({ result_meta: { duration: 60 } })],
  ["a song made of several parts", yue2Song({ result_meta: { abc: score, extended_duration_parts: 2 } })],
  ["a song by another model", sung({ engine: "acestep_cpp", params: {}, result_meta: { abc: score } })],
])("has nothing to pass on for %s", (_name, song) => {
  expect(scoreTransfer(song)).toBeUndefined();
});

const bytes = (count: number) => "ü".repeat(count / 2);
it.each<[string, Song, string | undefined]>([
  ["the largest score for YuE2", sung({ result_meta: { flash: { score: bytes(16 * 1024), plan: { duration: 360 } } } }), undefined],
  ["a larger score for YuE2", sung({ result_meta: { flash: { score: bytes(16 * 1024 + 2) } } }), "score_too_large"],
  ["a longer song for YuE2", sung({ result_meta: { flash: { score, plan: { duration: 360.1 } } } }), "song_too_long"],
  ["the largest score for Flash", yue2Song({ result_meta: { abc: bytes(32 * 1024), duration: 600, duration_source: "wav" } }), undefined],
  ["a larger score for Flash", yue2Song({ result_meta: { abc: bytes(32 * 1024 + 2) } }), "score_too_large"],
  ["a longer song for Flash", yue2Song({ result_meta: { abc: score, duration: 601, duration_source: "wav" } }), "song_too_long"],
])("checks %s in advance", (_name, song, problem) => {
  expect(transferProblem(scoreTransfer(song)!)).toBe(problem);
});

it("has every text in all app languages", () => {
  expect(Object.keys(rerecordTexts).sort()).toEqual(Object.keys(LANGS).sort());
  for (const texts of Object.values(rerecordTexts)) for (const text of Object.values(texts)) {
    const shown = typeof text === "string" ? text : text("A", "B", "C");
    expect(shown.trim()).not.toBe("");
    if (typeof text !== "string") for (const part of ["A", "B", "C"].slice(0, text.length)) expect(shown).toContain(part);
  }
});
