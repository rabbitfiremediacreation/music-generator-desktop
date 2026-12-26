import { expect, it } from "vitest";
import { easyMessages } from "./messages";

it("translates every Easy text into all twelve languages", () => {
  const languages = Object.values(easyMessages);
  expect(languages).toHaveLength(12);
  for (const texts of languages) {
    expect(texts).toHaveLength(easyMessages.en.length);
    expect(texts.every(text => text.trim())).toBe(true);
  }
});
