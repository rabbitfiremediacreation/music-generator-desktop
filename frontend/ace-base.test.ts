import { expect, it } from "vitest";
import { ACE_BASE_FAMILY, ACE_BASE_PROFILE, aceBaseParameter } from "./ace-base";
import { ACE_PINNED_REVISION, aceField } from "./ace-parameters";

it("describes ACE-Step 1.5 BASE as a non-turbo family with catalog 80 and engine auto 50", () => {
  expect(ACE_BASE_PROFILE.family).toBe(ACE_BASE_FAMILY);
  expect(ACE_BASE_PROFILE.turbo).toBe(false);
  expect(ACE_BASE_PROFILE.engineAutoSteps).toBe(50);
  expect(ACE_BASE_PROFILE.catalogRecommendedSteps).toBe(80);
  expect(ACE_BASE_PROFILE.engineAutoShift).toBe(1);
  expect(ACE_BASE_PROFILE.precisions).toEqual(["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
  expect(aceBaseParameter("inference_steps")?.ui).toBe("advanced");
  expect(aceBaseParameter("shift")?.default).toBe(1);
  expect(ACE_PINNED_REVISION).toBe("b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253");
});

it("reads a nested non-default shift without mutating the stored job params", () => {
  const params = Object.freeze({ inference_steps: 120, ace: Object.freeze({ shift: 2.5 }) });
  expect(aceField(params, "shift")).toBe(2.5);
  expect(params.ace.shift).toBe(2.5);
});
