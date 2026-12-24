import { expect, it } from "vitest";
import { errorText } from "./errors";

it("names why an extension failed on the desktop", () => {
  expect(errorText("extend_result_silent", "de")).toMatch(/nur Stille geliefert/);
  expect(errorText("extend_result_silent", "en")).toMatch(/only silence/);
  expect(errorText("extend_result_silent_older_gpu", "de")).toMatch(/Einstellungen → Labs/);
  expect(errorText("extend_result_silent_older_gpu", "en")).toMatch(/Settings → Labs/);
  expect(errorText("extend_result_invalid", "de")).toMatch(/anderen Seed/);
});

it("names the text that is too long for the model", () => {
  expect(errorText("text_budget_description_too_long", "de")).toMatch(/Beschreibung und Stil sind zusammen zu lang/);
  expect(errorText("text_budget_negative_too_long", "en")).toMatch(/negative prompt is too long/);
});

it("keeps unknown messages as they are", () => {
  expect(errorText("Engine stopped", "de")).toBe("Engine stopped");
});
