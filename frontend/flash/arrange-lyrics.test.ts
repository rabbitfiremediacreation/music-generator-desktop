import { expect, it } from "vitest";
import { arrangeLyrics } from "./arrange-lyrics";

const sections = ["intro", "verse", "chorus", "verse", "chorus"];
const lyrics = "[Verse 1]\nOne\n\n[Refrain]\nAll\n[Verse 2 - soft]\nTwo\n\n[Final Chorus]\nAll again";

it("moves, repeats and drops the words together with their sections", () => {
  expect(arrangeLyrics(lyrics, sections, [0, 1, 2, 3, 4])).toBe("[Verse 1]\nOne\n\n[Refrain]\nAll\n\n[Verse 2 - soft]\nTwo\n\n[Final Chorus]\nAll again");
  expect(arrangeLyrics(lyrics, sections, [2, 0, 1, 2, 4])).toBe("[Refrain]\nAll\n\n[Verse 1]\nOne\n\n[Refrain]\nAll\n\n[Final Chorus]\nAll again");
});

it("keeps an outro without its own section at the end of the last one", () => {
  const closing = `${lyrics}\n\n[Outro]\nBye`;
  expect(arrangeLyrics(closing, sections, [1, 4, 4])).toBe("[Verse 1]\nOne\n\n[Final Chorus]\nAll again\n\n[Final Chorus]\nAll again\n\n[Outro]\nBye");
  expect(arrangeLyrics(closing, sections, [4, 1])).toBeUndefined();
  expect(arrangeLyrics(closing, [...sections, "outro"], [5, 1])).toBe("[Outro]\nBye\n\n[Verse 1]\nOne");
});

it("gives up when a section is in doubt", () => {
  for (const [text, names] of [
    ["Just words", ["verse"]],
    ["Before\n[Verse]\nOne", ["verse"]],
    ["[Verse]\nOne\n[Pre-Chorus]\nRise\n[Chorus]\nAll", ["verse", "chorus"]],
    ["[Chorus]\nAll", ["verse", "chorus"]],
    ["[Interlude]\nOoh\n[Verse]\nOne", ["interlude", "verse", "interlude"]],
    ["[Verse]\nOne\n[Verse]\nTwo", ["verse"]],
    ["[Verse 1]\nOne\n[Verse 2]\nTwo", ["verse 2", "verse 1"]],
  ] as const) expect(arrangeLyrics(text, [...names], [0])).toBeUndefined();
});
