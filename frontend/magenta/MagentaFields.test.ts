import { expect, it } from "vitest";
import { magentaOptionsError } from "./MagentaFields";

it("accepts the pinned Magenta sampling overrides", () => {
  expect(magentaOptionsError({ temperature: 0.7, top_k: 40, cfg_musiccoca: 1.5, drumless: true })).toBeUndefined();
});

it("rejects sampling outside the recorder contract", () => {
  expect(magentaOptionsError({ temperature: -0.1 })).toBe("magenta_invalid_options");
  expect(magentaOptionsError({ top_k: 0 })).toBe("magenta_invalid_options");
  expect(magentaOptionsError({ cfg_musiccoca: 20.01 })).toBe("magenta_invalid_options");
});
