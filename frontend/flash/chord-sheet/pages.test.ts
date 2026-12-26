import { expect, it } from "vitest";
import { textRuns } from "./lines";
import { PAGE_COLUMNS, PAGE_LINES, sheetPages } from "./pages";

it("never separates chords from their words at the end of a page", () => {
  for (let offset = 0; offset < 4; offset++) {
    const pair = (_: unknown, index: number) => `Am    G/B\nZeile ${index}`;
    const pages = sheetPages([...Array(offset).fill("| C |"), ...Array.from({ length: 60 }, pair)].join("\n"));
    expect(pages.length).toBe(3);
    for (const page of pages) {
      const lines = page.split("\n");
      expect(lines.length).toBeLessThanOrEqual(PAGE_LINES);
      lines.forEach((line, index) => { if (line.startsWith("Am")) expect(lines[index + 1]).toMatch(/^Zeile/); });
    }
    expect(pages.join("\n").match(/Zeile/g)).toHaveLength(60);
  }
});

it("moves a heading to the page of its first lines", () => {
  const [first, second] = sheetPages([...Array(PAGE_LINES - 2).fill("Text"), "[Chorus]", "C", "Alle"].join("\n"));
  expect(first).not.toContain("[Chorus]");
  expect(second).toBe("[Chorus]\nC\nAlle");
});

it("breaks a long line together with its chords", () => {
  const words = "Und über den Dächern der schlafenden Stadt zieht langsam der Morgen herauf und wir gehen";
  const chords = `C${" ".repeat(PAGE_COLUMNS - 4)}Fmaj7/A${" ".repeat(6)}G`;
  const lines = sheetPages(`${chords}\n${words}`)[0].split("\n");
  expect(lines).toHaveLength(4);
  expect(lines.every(line => line.length <= PAGE_COLUMNS)).toBe(true);
  expect(lines[0]).toBe("C");
  expect(lines[2]).toMatch(/Fmaj7\/A +G$/);
  expect(`${lines[1]} ${lines[3]}`).toBe(words);
  const column = chords.indexOf("Fmaj7");
  expect(lines[3][lines[2].indexOf("Fmaj7")]).toBe(words[column]);
});

it("leaves no gap where the rest of a long line has no chords", () => {
  const words = "Und über den Dächern der schlafenden Stadt zieht langsam der Morgen herauf und wir gehen";
  expect(sheetPages(`C      G\n${words}`)[0].split("\n")).toEqual(["C      G", words.slice(0, 67), words.slice(68)]);
});

it("breaks a line without any gap and never inside a wide character", () => {
  const [page] = sheetPages(`${"a".repeat(PAGE_COLUMNS + 5)}\n\nx${"海".repeat(40)}`);
  expect(page.split("\n")).toEqual(["a".repeat(PAGE_COLUMNS), "aaaaa", "", `x${"海".repeat(35)}`, "海".repeat(5)]);
});

it("keeps every line of a sheet that is empty or only has chords", () => {
  expect(sheetPages("")).toEqual([]);
  expect(sheetPages(Array(100).fill("C  G").join("\n")).join("\n").split("\n")).toHaveLength(100);
});

it("starts text at its column, with every wide character on its own", () => {
  expect(textRuns("Am 海ー x")).toEqual([
    { column: 0, text: "Am " }, { column: 3, text: "海" }, { column: 5, text: "ー" }, { column: 7, text: " x" },
  ]);
  expect(textRuns("")).toEqual([]);
});
