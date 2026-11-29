import { expect, it } from "vitest";
import {
  TEXT2MIDI_DEFAULT_MAX_TOKENS,
  TEXT2MIDI_PINNED_RUNTIME_REVISION,
  TEXT2MIDI_PRECISION,
  TEXT2MIDI_PROFILE,
  text2midiField,
  text2midiOptionsError,
  text2midiParameter,
} from "./text2midi";

it("describes the pinned Text2midi CPU REMI runner", () => {
  expect(TEXT2MIDI_PROFILE.precision).toBe(TEXT2MIDI_PRECISION);
  expect(TEXT2MIDI_PROFILE.revision).toBe(TEXT2MIDI_PINNED_RUNTIME_REVISION);
  expect(text2midiParameter("max_tokens")?.default).toBe(TEXT2MIDI_DEFAULT_MAX_TOKENS);
  expect(text2midiParameter("max_tokens")?.ui).toBe("direct");
  expect(text2midiParameter("temperature")?.runnerField).toBe("--temperature");
  expect(text2midiParameter("prompt_token_limit")?.ui).toBe("engine_fixed");
});

it("reads a nested non-default token budget without mutating the stored job params", () => {
  const params = Object.freeze({ caption: "piano waltz", text2midi: Object.freeze({ max_tokens: 768 }) });
  expect(text2midiField(params, "max_tokens")).toBe(768);
  expect(params.text2midi.max_tokens).toBe(768);
  expect(text2midiField(params, "temperature")).toBeUndefined();
  expect(text2midiOptionsError({ max_tokens: 768 })).toBeUndefined();
  expect(text2midiOptionsError({ max_tokens: 0 })).toBe("text2midi_invalid_options");
  expect(text2midiOptionsError({ temperature: 2.5 })).toBe("text2midi_invalid_options");
});
