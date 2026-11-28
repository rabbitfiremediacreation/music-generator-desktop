import { expect, it, vi } from "vitest";
vi.mock("./i18n.js", () => ({ I18N: Object.fromEntries(["de", "en", "es", "fr", "it", "pt", "tr", "pl", "ru", "uk", "ja", "zh"].map(language => [language, {}])) }));
import { I18N } from "./i18n.js";
import "./desktop-i18n";

it("names song generation as music generation without relying on a later override", () => {
  const texts = I18N as Record<string, Record<string, unknown>>;
  expect(texts.en.desktop_progress_generation).toBe("Generating music");
  expect(texts.de.desktop_progress_generation).toBe("Musik wird generiert");
});
