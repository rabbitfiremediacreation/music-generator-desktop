import type { PromptExample } from "../prompt-examples";

/** Shorter sounds are cut from a longer one. Mirrors `SHORTEST_UNCUT_SECONDS` in `src-tauri/src/labs/sound_effects.rs`. */
export const SHORTEST_UNCUT_SECONDS = 5;

const PROMPTS = {
  sound_example_footsteps: "Footsteps on gravel, steady walking pace, close perspective, crisp natural stone texture",
  sound_example_horn: "Car horn honking on a city street, short honk, close perspective, realistic",
  sound_example_birds: "Birds chirping in a forest in the early morning, natural ambience, gentle breeze",
  sound_example_thunder: "Thunderstorm with heavy rain and rolling thunder, natural outdoor ambience",
  sound_example_train: "Steam train passing by on railway tracks, rhythmic wheels, whistle",
};

/** The descriptions of the listening test, named in the language of the interface. */
export function soundExamples(t: (key: string) => string): PromptExample[] {
  return Object.entries(PROMPTS).map(([key, prompt]) => ({ name: t(key), prompt, style: "" }));
}
