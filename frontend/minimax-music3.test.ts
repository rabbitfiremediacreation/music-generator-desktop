import { expect, it } from "vitest";
import {
  MINIMAX_DEFAULT_FLOW_STEPS,
  MINIMAX_MODE,
  MINIMAX_MUSIC3_PROFILE,
  MINIMAX_PINNED_PRECISION,
  MINIMAX_PINNED_RUNTIME_REVISION,
  minimaxField,
  minimaxOptionsError,
  minimaxParameter,
} from "./minimax-music3";

it("describes the pinned MiniMax-Music3 offline Q4/Q8/Q4 preview", () => {
  expect(MINIMAX_MUSIC3_PROFILE.mode).toBe(MINIMAX_MODE);
  expect(MINIMAX_MUSIC3_PROFILE.precision).toBe(MINIMAX_PINNED_PRECISION);
  expect(MINIMAX_MUSIC3_PROFILE.revision).toBe(MINIMAX_PINNED_RUNTIME_REVISION);
  expect(MINIMAX_MUSIC3_PROFILE.releaseHold).toBe(true);
  expect(minimaxParameter("num_inference_steps")?.default).toBe(MINIMAX_DEFAULT_FLOW_STEPS);
  expect(minimaxParameter("num_inference_steps")?.ui).toBe("advanced");
  expect(minimaxParameter("duration")?.runnerField).toBe("duration_sec");
  expect(minimaxParameter("language_model_gguf")?.ui).toBe("engine_fixed");
});

it("reads a nested non-default flow step count without mutating the stored job params", () => {
  const params = Object.freeze({ duration: 180, minimax: Object.freeze({ num_inference_steps: 48 }) });
  expect(minimaxField(params, "num_inference_steps")).toBe(48);
  expect(params.minimax.num_inference_steps).toBe(48);
  expect(minimaxField(params, "guidance_scale")).toBeUndefined();
  expect(minimaxOptionsError({ num_inference_steps: 48 })).toBeUndefined();
  expect(minimaxOptionsError({ num_inference_steps: 0 })).toBe("minimax_invalid_options");
  expect(minimaxOptionsError({ ensemble_takes: 2 })).toBe("minimax_ensemble_unsupported");
});
