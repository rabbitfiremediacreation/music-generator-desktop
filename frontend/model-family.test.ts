import { expect, it } from "vitest";
import { modelFamilyName, withModelFamily } from "./model-family";

const providers = [{ id: "ace-step", name: "ACE-Step 1.5" }, { id: "heartmula", name: "HeartMuLa 3B Happy New Year" }];

it("uses the catalog name and shortens checkpoint-specific provider names", () => {
  expect(modelFamilyName(providers, "ace-step")).toBe("ACE-Step 1.5");
  expect(modelFamilyName(providers, "heartmula")).toBe("HeartMuLa");
  expect(modelFamilyName(providers, "unknown")).toBeUndefined();
});

it("prefixes the family only when the label does not already start with it", () => {
  expect(withModelFamily("ACE-Step 1.5", "XL")).toBe("ACE-Step 1.5 · XL");
  expect(withModelFamily("YuE2 3B", "YuE2 3B · BF16")).toBe("YuE2 3B · BF16");
  expect(withModelFamily(undefined, "custom")).toBe("custom");
});
