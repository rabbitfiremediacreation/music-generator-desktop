import { expect, it } from "vitest";
import catalog from "../../../models/catalog.json";
import type { ModelSelection } from "../../types";
import { modelInferenceOptions, restoreModelInference } from "./model-inference";

const ace = (synthesis: string): ModelSelection => ({
  provider: "ace-step", synthesis, language: "acestep-5Hz-lm-0.6B-Q8_0.gguf",
});

const shifts: [family: string, recommended: number | undefined, legacy: number | undefined][] = [
  ["acestep-v15-base", 1, 1],
  ["acestep-v15-sft", 1, 1],
  ["acestep-v15-sftturbo50", 3, 3],
  ["acestep-v15-turbo", 3, 3],
  ["acestep-v15-turbo-continuous", undefined, undefined],
  ["acestep-v15-turbo-shift1", 1, 3],
  ["acestep-v15-turbo-shift3", 3, 3],
  ["acestep-v15-xl-base", 3, 1],
  ["acestep-v15-xl-sft", 1, 1],
  ["acestep-v15-xl-sftturbo50", 3, 3],
  ["acestep-v15-xl-turbo", 3, 3],
];

it("covers every published ACE-Step family", () => {
  const published = new Set(catalog.models
    .filter(model => model.provider === "ace-step" && model.role === "synthesis")
    .map(model => model.file.slice(0, model.file.lastIndexOf("-"))));
  expect([...published].sort()).toEqual(shifts.map(([family]) => family).sort());
});

it.each(shifts)("sends the recommended shift of %s with a new song", (family, recommended) => {
  expect(modelInferenceOptions(ace(`${family}-Q8_0.gguf`), {}).ace?.shift).toBe(recommended);
});

it.each(shifts)("restores older songs of %s with the shift the engine used", (family, _recommended, legacy) => {
  expect(restoreModelInference({} as never, ace(`${family}-Q8_0.gguf`)).ace?.shift).toBe(legacy);
});

it("keeps a chosen shift", () => {
  expect(modelInferenceOptions(ace("acestep-v15-turbo-shift1-Q8_0.gguf"), { ace: { shift: 2.5 } }).ace?.shift).toBe(2.5);
});
