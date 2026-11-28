// @vitest-environment happy-dom
import { afterEach, expect, it } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { I18nProvider, useI18n } from "./i18n";
import { LANGS, type Language } from "../locales";
import { I18N, setLang } from "../i18n.js";

afterEach(cleanup);

const languages = Object.keys(LANGS) as Language[];

it.each(languages)("registers every desktop translation for %s", (language) => {
  const keys = new Set(Object.values(I18N).flatMap(Object.keys));
  const messages = new Map<string, unknown>(Object.entries(I18N[language]));
  const missingKeys = [...keys].filter((key) => {
    const message = messages.get(key);
    return typeof message !== "function" && (typeof message !== "string" || !message.trim());
  }).sort();

  expect(missingKeys).toEqual([]);
});

function placeholders(message: unknown) {
  if (typeof message === "function") {
    const args = [91001, 92002, 93003, 94004];
    return (String(message(...args)).match(/91001|92002|93003|94004/g) ?? []).sort();
  }
  return typeof message === "string" ? (message.match(/\{\w+\}/g) ?? []).sort() : [];
}

it.each(languages)("preserves desktop message placeholders for %s", (language) => {
  const messages = new Map<string, unknown>(Object.entries(I18N[language]));
  const mismatches = Object.entries(I18N.en).filter(([key, source]) =>
    placeholders(source).join() !== placeholders(messages.get(key)).join(),
  ).map(([key]) => key);

  expect(mismatches).toEqual([]);
});

function Example() {
  const { language, setLanguage, t } = useI18n();
  return <><input aria-label="draft" defaultValue="my song" /><span>{t("save")}</span><button onClick={() => setLanguage(language === "de" ? "en" : "de")}>switch</button></>;
}

it("reactively translates without replacing the user's draft", () => {
  setLang("de");
  render(<I18nProvider><Example /></I18nProvider>);
  fireEvent.change(screen.getByLabelText("draft"), { target: { value: "retain me" } });
  fireEvent.click(screen.getByText("switch"));
  expect((screen.getByLabelText("draft") as HTMLInputElement).value).toBe("retain me");
  expect(document.documentElement.lang).toBe("en");
  expect(screen.getByText("SAVE")).toBeTruthy();
  expect(Object.keys(LANGS)).toHaveLength(12);
});
