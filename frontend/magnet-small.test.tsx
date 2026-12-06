// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, expect, it } from "vitest";
import { MagnetSmallFields } from "./magnet-small-fields";
import {
  AUDIOCRAFT_REVISION,
  CHECKPOINT_REVISION,
  CODEBOOK_STAGES,
  DEFAULT_DECODING_STEPS,
  DEFAULT_SPAN_ARRANGEMENT,
  DEFAULT_TEMPERATURE,
  DURATION_SECONDS,
  NON_DEFAULT_REGRESSION,
  PRECISION,
  PROFILE,
  RECOMMENDED_30S_DECODING_STEPS,
  compatibleOnModelChange,
  defaults,
  effective,
  generationKwargs,
  magnetParameter,
  matches,
  matchesSelection,
  requestFromEditor,
  restoreFromSong,
  validate,
} from "./magnet-small";

afterEach(() => cleanup());

it("describes the pinned MAGNeT Small 30s CPU PyTorch profile", () => {
  expect(PROFILE).toBe("magnet-small-30secs");
  expect(matches(PROFILE)).toBe(true);
  expect(matches("audiocraft/magnet-small-30secs")).toBe(true);
  expect(matchesSelection({ provider: "audiocraft", synthesis: PROFILE, language: "" })).toBe(true);
  expect(matches("musicgen-small")).toBe(false);
  expect(matches("magnet-small-10secs")).toBe(false);
  expect(PRECISION).toBe("PyTorch");
  expect(DURATION_SECONDS).toBe(30);
  expect(CODEBOOK_STAGES).toBe(4);
  expect(AUDIOCRAFT_REVISION).toBe("72cb16f9fb239e9cf03f7bd997198c7d7a67a01c");
  expect(CHECKPOINT_REVISION).toBe("7d62a3ef839d51abb5f087ac72732d6f45301460");
  expect(magnetParameter("temperature")?.default).toBe(3);
  expect(magnetParameter("decoding_steps")?.runnerValue).toEqual([20, 10, 10, 10]);
  expect(magnetParameter("span_arrangement")?.ui).toBe("advanced");
  expect(magnetParameter("duration")?.ui).toBe("direct");
});

it("uses AudioCraft 1.3.0 MAGNeT API defaults for omitted and legacy jobs", () => {
  expect(defaults()).toMatchObject({
    temperature: DEFAULT_TEMPERATURE,
    decoding_steps: [...DEFAULT_DECODING_STEPS],
    span_arrangement: DEFAULT_SPAN_ARRANGEMENT,
    use_sampling: true,
    top_p: 0.9,
    top_k: 0,
    max_cfg_coef: 10,
    min_cfg_coef: 1,
  });
  expect(effective({})).toEqual(defaults());
  expect(restoreFromSong({ duration: 30, seed: 133 })).toEqual(defaults());
  expect(restoreFromSong({ magnet: { temperature: 1.5 } }).temperature).toBe(1.5);
  expect(restoreFromSong({ magnet: { temperature: 1.5 } }).decoding_steps).toEqual([20, 10, 10, 10]);
});

it("keeps a non-default temperature and 30s stages through editor mapping", () => {
  expect(validate(NON_DEFAULT_REGRESSION)).toBeUndefined();
  expect(requestFromEditor(NON_DEFAULT_REGRESSION)).toMatchObject({
    duration: 30,
    magnet: { temperature: 1.5, decoding_steps: [...RECOMMENDED_30S_DECODING_STEPS], span_arrangement: "stride1" },
  });
  expect(generationKwargs(NON_DEFAULT_REGRESSION)).toMatchObject({
    temperature: 1.5,
    decoding_steps: [60, 10, 10, 10],
    span_arrangement: "stride1",
  });
  expect(generationKwargs(NON_DEFAULT_REGRESSION)).not.toHaveProperty("duration");
  expect(generationKwargs(NON_DEFAULT_REGRESSION)).not.toHaveProperty("temp");
  expect(validate({ temperature: -1 })).toBe("magnet_invalid_temperature");
  expect(validate({ decoding_steps: [20, 10, 10] })).toBe("magnet_invalid_decoding_steps");
  expect(validate({ min_cfg_coef: 8, max_cfg_coef: 4 })).toBe("magnet_invalid_cfg_anneal");
  expect(validate({ duration: 29 })).toBe("magnet_invalid_duration");
});

it("drops MAGNeT-only fields when leaving the profile and restores a historical 30s job", () => {
  const saved = restoreFromSong({
    duration: 30,
    magnet: { temperature: 1.5, decoding_steps: [60, 10, 10, 10], span_arrangement: "stride1" },
    model_selection: { provider: "audiocraft", synthesis: PROFILE, language: "" },
  });
  expect(saved.temperature).toBe(1.5);
  expect(saved.decoding_steps).toEqual([60, 10, 10, 10]);
  const next = compatibleOnModelChange({ duration: 30, magnet: { temperature: 1.5 } }, "musicgen-small");
  expect(next.magnet).toBeUndefined();
  expect(next.duration).toBe(30);
});

function Editor() {
  const [values, setValues] = useState(defaults());
  return <MagnetSmallFields values={values} onChange={setValues} language="en" />;
}

it("lets the editor restore MAGNeT API defaults after a non-default temperature", () => {
  render(<Editor />);
  const temperature = screen.getByLabelText("Temperature") as HTMLInputElement;
  fireEvent.change(temperature, { target: { value: "1.5" } });
  expect(temperature.value).toBe("1.5");
  fireEvent.click(screen.getByRole("button", { name: "Reset MAGNeT settings" }));
  expect((screen.getByLabelText("Temperature") as HTMLInputElement).value).toBe("3");
});
