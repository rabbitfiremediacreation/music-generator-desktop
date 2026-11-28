import { expect, it } from "vitest";
import { I18N } from "./i18n.js";
import { drumKeys } from "./drums-i18n";
import { LANGS } from "./locales";

it("translates every drum resynthesis text in every desktop language", () => {
  const dictionaries = I18N as unknown as Record<string, Record<string, unknown>>;
  for (const lang of Object.keys(LANGS)) {
    for (const key of drumKeys) {
      expect(dictionaries[lang][key], `${lang} ${key}`).toEqual(expect.stringMatching(/\S/));
    }
  }
  expect(dictionaries.de.drum_pad_open_hat).toBe("Hi-Hat offen");
  expect(dictionaries.en.stem_drum_midi_invalid).toBe("The MIDI file could not be read.");
});
