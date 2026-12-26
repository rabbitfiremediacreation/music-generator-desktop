import { expect, it } from "vitest";
import type { FlashSheetSection } from "../types";
import { chordSheet } from "./layout";

const section = (name: string, bars: number, ...chords: [string, number][]): FlashSheetSection =>
  ({ name, bars, chords: chords.map(([name, bar]) => ({ name, bar })) });
const names: Record<string, string> = { intro: "Intro", chorus: "Refrain", outro: "Outro" };
/** The sheet without its header, for a song in C at 120 BPM. */
function sheet(sections: FlashSheetSection[], lyrics: string) {
  const text = chordSheet({ key: "C", tempo: 120, metre: "4/4", sections }, lyrics, { header: ["Title", "Facts"], section: name => names[name] ?? name });
  expect(text.startsWith("Title\nFacts\n\n")).toBe(true);
  return text.slice("Title\nFacts\n\n".length);
}

const intro = section("intro", 2, ["C", 0], ["G", 1]);
const verse = section("verse", 4, ["C", 0], ["Am", 1], ["F", 2], ["G", 3]);
const chorus = section("chorus", 2, ["F", 0], ["C", 1]);

it("shares the bars of matching sections out to their lines", () => {
  expect(sheet([intro, verse, chorus], "[Verse 1]\nGrüße vom Meer\nüber den Wind\n\n[Chorus]\nBleib noch")).toBe(`[Intro]
| C | G |

[Verse 1]
C      Am
Grüße vom Meer
F     G
über den Wind

[Chorus]
F    C
Bleib noch
`);
});

it("counts decomposed umlauts and wide characters by the columns they take", () => {
  const line = (text: string) => sheet([chorus], `[Chorus]\n${text}`).split("\n")[1];
  expect(line("Bläue für Vögel".normalize("NFD"))).toBe(line("Bläue für Vögel"));
  expect(line("夜の海")).toBe("F  C");
});

it("gives each repeated chorus its own chords", () => {
  const last = section("chorus", 2, ["Dm", 0], ["C", 1]);
  const text = sheet([verse, chorus, verse, last], "[Verse]\nEins\n[Chorus]\nAlle zusammen\n[Verse]\nZwei\n[Final Chorus]\nAlle zusammen");
  expect(text).toContain("[Chorus]\nF     C\nAlle zusammen");
  expect(text).toContain("[Final Chorus]\nDm    C\nAlle zusammen");
});

it("keeps several chords of a bar apart, even above a short line", () => {
  const busy = section("chorus", 1, ["Cmaj7", 0], ["Am7", 0.25], ["Dm7", 0.5], ["G7", 0.75]);
  expect(sheet([busy], "[Chorus]\nOh")).toBe("[Chorus]\nCmaj7 Am7 Dm7 G7\nOh\n");
  expect(sheet([busy], "")).toBe("[Refrain]\n| Cmaj7 Am7 Dm7 G7 |\n");
});

it("leaves out the chord line where no chord starts, when a section has more lines than bars", () => {
  expect(sheet([chorus], "[Chorus]\nEins\nZwei\nDrei\nVier")).toBe("[Chorus]\nF\nEins\nZwei\nC\nDrei\nVier\n");
});

it("sings an outro without its own section at the end of the last one", () => {
  expect(sheet([chorus], "[Chorus]\nBleib noch\n\n[Outro]\nLeb wohl")).toBe("[Chorus]\nF\nBleib noch\n\n[Outro]\nC\nLeb wohl\n");
});

it("puts bars above the sections when score and lyrics do not match", () => {
  expect(sheet([intro, verse, chorus], "[Verse]\nEins\n\n[Pre-Chorus]\nDazwischen\n\n[Chorus]\nAlle")).toBe(`[Intro]
| C | G |

[Verse]
| C | Am | F | G |
Eins

[Pre-Chorus]
Dazwischen

[Chorus]
| F | C |
Alle
`);
});

it("does not guess for lyrics without section names", () => {
  expect(sheet([intro, chorus], "Nur Worte\nohne Namen")).toBe("[Intro]\n| C | G |\n\n[Refrain]\n| F | C |\n\nNur Worte\nohne Namen\n");
  expect(sheet([section("", 2, ["C", 0])], "Nur Worte")).toBe("| C | C |\n\nNur Worte\n");
});

it("lists the bars of an instrumental with the chord that still sounds", () => {
  const long = section("intro", 6, ["C", 1], ["G", 2.5], ["N.C.", 5]);
  expect(sheet([long], "")).toBe("[Intro]\n| N.C. | C | C G | G |\n| G | N.C. |\n");
});
