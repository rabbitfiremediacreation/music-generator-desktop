// @vitest-environment happy-dom
import { expect, it } from "vitest";
import { I18N } from "./i18n.js";
import { LANGS } from "./locales";
import "./desktop-locales";
import "./model-profile-i18n";
import { profileUnavailableText } from "./model-unavailable";

type Profile = Parameters<typeof profileUnavailableText>[0];
type Message = string | ((...args: (string | number)[]) => string);

const GIB = 1024 ** 3;
const bytes = (value: number) => `${value / GIB} GiB`;
const languages = Object.keys(LANGS) as (keyof typeof LANGS)[];

function text(profile: Profile, language: keyof typeof LANGS = "de") {
  const messages = I18N[language] as unknown as Record<string, Message>;
  return profileUnavailableText(profile, (key, ...args) => {
    const message = messages[key];
    return typeof message === "function" ? message(...args) : message;
  }, bytes);
}

it("names the required and available graphics memory", () => {
  expect(text({ unavailable_vram: { required_bytes: 7.5 * GIB, available_bytes: 6 * GIB } }))
    .toBe("Benötigt mindestens 7.5 GiB Grafikspeicher (dieser Rechner: 6 GiB).");
});

it("states that the graphics memory is unknown instead of naming a value", () => {
  expect(text({ unavailable_vram: { required_bytes: 7.5 * GIB, available_bytes: null } }))
    .toBe("Benötigt mindestens 7.5 GiB Grafikspeicher. Auf diesem Rechner ließ sich kein eigener Grafikspeicher ermitteln.");
});

it.each(languages)("translates both graphics memory messages (%s)", language => {
  const known = text({ unavailable_vram: { required_bytes: 8 * GIB, available_bytes: 6 * GIB } }, language);
  const unknown = text({ unavailable_vram: { required_bytes: 8 * GIB, available_bytes: null } }, language);
  expect(known).toContain("8 GiB");
  expect(known).toContain("6 GiB");
  expect(unknown).toContain("8 GiB");
  expect(unknown).not.toMatch(/null|undefined|NaN/);
  if (language !== "en") expect([known, unknown].join()).not.toContain("graphics memory");
});
