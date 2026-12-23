import { expect, it } from "vitest";
import type { Song } from "../../types";
import { analyzedValues, INITIAL_VALUES, songValues } from "./form-state";

it.each([
  [-10, 0], [0, 0], [30, 0], [50, 0], [50.4, 0], [50.5, 51], [123.7, 124], [200.4, 200], [250, 200], ["90.8", 91],
])("maps analyzed tempo %s to the integer backend domain %s", (bpm, expected) => {
  expect(analyzedValues({ ...INITIAL_VALUES, bpm: 120 }, { bpm }, false).bpm).toBe(expected);
});
it.each([undefined, null, "", "n/a", NaN, Infinity, -Infinity])("preserves the chosen tempo when analysis gives %s", bpm => {
  expect(analyzedValues({ ...INITIAL_VALUES, bpm: 120 }, { bpm }, false).bpm).toBe(120);
});
it("keeps the microphone description ahead of an engine prompt", () => {
  expect(analyzedValues(INITIAL_VALUES, { caption: "Follow my hummed melody", prompt: "engine prompt" }, true).prompt).toBe("Follow my hummed melody");
});

it("restores MiniMax's canonical caption when it was supplied without a prompt field", () => {
  const caption = "Global Metadata: folk\nVocal Details: warm\nArrangement: strings";
  const params = { model_selection: { provider: "minimax-music3", synthesis: "q4-0-q8-0-q4-0", language: "" }, caption, prompt: "" };
  const song = { params, caption, title: null, seed: 41 } as Song;
  expect(songValues(song, null)).toMatchObject({ prompt: caption, style: "" });
  const authored = { ...song, params: { ...params, style: "folk", prompt: "An open road" } };
  expect(songValues(authored, null)).toMatchObject({ prompt: "An open road", style: "folk" });
});

it.each([{ style: "" }, {}])("puts the description of a Flash song from a client into the form once %j", style => {
  const caption = "Warm jazz at night";
  const params = { model_selection: { provider: "ace-music-flash", synthesis: "ace-music-flash-native-4bit", language: "" }, caption, prompt: "", ...style };
  const song = { params, caption, title: null, seed: 41 } as Song;
  expect(songValues(song, null)).toMatchObject({ prompt: caption, style: "" });
  const authored = { ...song, params: { ...params, style: "jazz", prompt: "A calm night" }, caption: "jazz, A calm night" };
  expect(songValues(authored, null)).toMatchObject({ prompt: "A calm night", style: "jazz" });
});

it.each(["text2midi", "minimax-music3"])("reopens a style-only %s job without copying the effective text into Prompt", provider => {
  const caption = "巴萨诺瓦, jazz";
  const params = { model_selection: { provider, synthesis: "model", language: "" },
    caption, model_input: caption, prompt: "  ", style: "  巴萨诺瓦, jazz  " };
  const song = { params, caption, title: null, seed: 41, output_kind: provider === "text2midi" ? "midi" : "audio" } as Song;
  expect(songValues(song, null)).toMatchObject({ prompt: params.prompt, style: params.style });
});
