import { boundedDuration } from "../generation-limits";
import { modelInferenceOptions } from "../react/generation/model-inference";
import { VOCAL_LANGUAGES } from "../react/generation/form-state";
import { hasLyricText } from "../react/generation/lyrics-mode";
import type { Generation, GenerationFormPreferences, ModelAbilities, ModelSelection } from "../types";

export interface EasyDraft { prompt: string; style: string; duration: number; vocals: boolean; lyrics: string; variants: number }

/** Whether the song gets vocals. Some models only sing, others only play. */
export function sings(draft: EasyDraft, abilities: ModelAbilities): boolean {
  return abilities.lyrics && (draft.vocals || !abilities.instrumental);
}

/** Lyrics the model writes itself follow the interface language; own lyrics carry their language with them. */
function vocalLanguage(lyrics: string, language: string): string {
  if (lyrics) return "";
  return VOCAL_LANGUAGES.includes(language) ? language : "en";
}

/** Use random seeds and the values the app recommends for this model and computer. */
export function easyRequest(draft: EasyDraft, { selection, abilities, defaults, language }: {
  selection: ModelSelection; abilities: ModelAbilities; defaults: GenerationFormPreferences; language: string;
}): Generation {
  const vocals = sings(draft, abilities);
  const lyrics = vocals && hasLyricText(draft.lyrics) ? draft.lyrics : "";
  const { steps, cfg_scale } = abilities.inference ?? {};
  return {
    model_selection: selection, title: "", prompt: draft.prompt, style: draft.style, lyrics,
    instrumental: abilities.instrumental && !vocals, keep_caption: true, folder_id: null, seed: -1, variants: draft.variants,
    duration: boundedDuration(draft.duration, abilities),
    ...(abilities.advanced && {
      bpm: 0, keyscale: "", timesignature: "", vocal_language: vocals ? vocalLanguage(lyrics, language) : "",
      inference_steps: defaults.inference_steps, lm_temperature: defaults.lm_temperature,
    }),
    ...(steps && { inference_steps: steps.default }),
    ...(cfg_scale && { cfg_scale: cfg_scale.default }),
    ...modelInferenceOptions(selection, {}),
  };
}
