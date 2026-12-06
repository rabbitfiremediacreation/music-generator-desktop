// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import {
  ACE_SFT_FILES, aceSftDefaults, aceSftError, aceSftRequestPatch, aceSftText,
  compatibleAceSft, effectiveAceSft, isAceSftSelection, isAceSftSynthesis, restoreAceSft,
} from "./ace-sft";
import { AceSftFields } from "./react/generation/AceSftFields";

afterEach(() => cleanup());

it("recognizes every SFT precision and no sibling ACE-Step family", () => {
  expect(ACE_SFT_FILES).toEqual([
    "acestep-v15-sft-BF16.gguf",
    "acestep-v15-sft-Q4_K_M.gguf",
    "acestep-v15-sft-Q5_K_M.gguf",
    "acestep-v15-sft-Q6_K.gguf",
    "acestep-v15-sft-Q8_0.gguf",
  ]);
  for (const file of ACE_SFT_FILES) {
    expect(isAceSftSynthesis(file)).toBe(true);
    expect(isAceSftSelection({ provider: "ace-step", synthesis: file, language: "acestep-5Hz-lm-0.6B-Q8_0.gguf" })).toBe(true);
  }
  expect(isAceSftSynthesis("acestep-v15-sftturbo50-Q8_0.gguf")).toBe(false);
  expect(isAceSftSynthesis("acestep-v15-xl-sft-Q8_0.gguf")).toBe(false);
  expect(isAceSftSynthesis("acestep-v15-base-Q8_0.gguf")).toBe(false);
  expect(isAceSftSelection({ provider: "ace-step", synthesis: "acestep-v15-base-Q8_0.gguf", language: "lm.gguf" })).toBe(false);
});

it("uses catalog 80 on GPU and historical 50 when an old job omitted extras", () => {
  expect(aceSftDefaults("gpu").inference_steps).toBe(80);
  expect(aceSftDefaults("cpu").inference_steps).toBe(30);
  const restored = restoreAceSft({
    model_selection: { provider: "ace-step", synthesis: "acestep-v15-sft-Q8_0.gguf", language: "lm.gguf" },
    inference_steps: 50,
  });
  expect(restored).toMatchObject({
    inference_steps: 50, lm_temperature: 0.85, guidance_scale: 1, shift: 1, lm_cfg_scale: 2, use_cot_caption: false,
  });
  expect(restoreAceSft({}).inference_steps).toBe(50);
});

it("stores a non-default guidance and 80 steps on the outgoing request patch", () => {
  const patch = aceSftRequestPatch({ ...aceSftDefaults("gpu"), inference_steps: 80, guidance_scale: 1.5, lm_cfg_scale: 3 });
  expect(patch).toMatchObject({
    inference_steps: 80, guidance_scale: 1.5, shift: 1, lm_cfg_scale: 3, keep_caption: true, solver: "euler",
    ace: { guidance_scale: 1.5, shift: 1, lm_cfg_scale: 3, solver: "euler" },
  });
  expect(restoreAceSft({ inference_steps: 80, ace: { guidance_scale: 1.5 } }).guidance_scale).toBe(1.5);
  expect(aceSftError({ ...aceSftDefaults(), inference_steps: 201 })).toBe("ace_sft_invalid_steps");
  expect(effectiveAceSft({ ...aceSftDefaults(), lm_temperature: 1.2 }, true).lm_temperature).toBe(0.85);
  expect(effectiveAceSft({ ...aceSftDefaults(), lm_temperature: 1.2 }, false).lm_temperature).toBe(1.2);
});

it("drops turbo-only sampling when switching onto SFT", () => {
  expect(compatibleAceSft("acestep-v15-turbo-Q8_0.gguf", { ...aceSftDefaults(), inference_steps: 8, shift: 3 })).toMatchObject({
    inference_steps: 80, shift: 1,
  });
  expect(compatibleAceSft("acestep-v15-sft-Q5_K_M.gguf", { ...aceSftDefaults(), inference_steps: 8, shift: 3 })).toMatchObject({
    inference_steps: 8, shift: 3,
  });
});

it("lets the editor change guidance away from the SFT default and restore model defaults", () => {
  const t = aceSftText("de");
  let current = aceSftDefaults("gpu");
  const view = render(<AceSftFields values={current} language="de" onChange={next => { current = next; }} />);
  const guidance = screen.getByLabelText(t.guidance) as HTMLInputElement;
  expect(guidance.value).toBe("1");
  fireEvent.change(guidance, { target: { value: "1.5" } });
  expect(current.guidance_scale).toBe(1.5);
  view.rerender(<AceSftFields values={current} language="de" onChange={next => { current = next; }} />);
  fireEvent.click(screen.getByRole("button", { name: t.reset }));
  expect(current.guidance_scale).toBe(1);
  expect(current.inference_steps).toBe(80);
});
