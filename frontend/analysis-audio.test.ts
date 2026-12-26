import { expect, it } from "vitest";
import { analysisFilename, isAnalysisFile } from "./analysis-audio";

it("accepts only recordings the app can prepare for analysis", () => {
  for (const name of ["idea.wav", "IDEA.MP3", "idea.flac", "memo.m4a", "loop.ogg", "mix.aif", "Mix.AIFF"]) expect(isAnalysisFile(name)).toBe(true);
  for (const name of ["voice.opus", "recording"]) expect(isAnalysisFile(name)).toBe(false);
});

it("treats only names without an extension as WAV recordings", () => {
  expect(analysisFilename("recording")).toBe("recording.wav");
  expect(analysisFilename("idea.mp3")).toBe("idea.mp3");
  expect(analysisFilename("memo.m4a")).toBe("memo.m4a");
});
