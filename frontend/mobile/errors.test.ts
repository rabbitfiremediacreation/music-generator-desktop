import { expect, it } from "vitest";
import { errorText } from "./errors";

it("names why an extension failed on the desktop", () => {
  expect(errorText("extend_result_silent", "de")).toMatch(/nur Stille geliefert/);
  expect(errorText("extend_result_silent", "en")).toMatch(/only silence/);
  expect(errorText("extend_result_invalid", "de")).toMatch(/anderen Seed/);
});

it("keeps unknown messages as they are", () => {
  expect(errorText("Engine stopped", "de")).toBe("Engine stopped");
});
