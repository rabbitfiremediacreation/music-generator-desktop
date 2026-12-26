import type { FlashChordSheet, FlashSheetSection } from "../types";
import { isSameSection, lyricBlocks, matchLyrics } from "../lyric-sections";
import { columns, isHeading } from "./lines";

const BARS_PER_LINE = 4;
const SILENCE = "N.C.";

/** What the sheet says around chords and lyrics, in the language of the interface. */
export interface SheetLabels { header: string[]; section: (name: string) => string }

/** Every bar with the chords that sound in it, four bars to a line. */
function barLines({ bars, chords }: FlashSheetSection): string[] {
  const cells = Array.from({ length: bars }, (_, bar) => {
    const inside = chords.filter(chord => Math.floor(chord.bar) === bar);
    const sounding = chords.filter(chord => chord.bar < bar).at(-1)?.name ?? SILENCE;
    return [...(inside[0]?.bar === bar ? [] : [sounding]), ...inside.map(chord => chord.name)].join(" ");
  });
  return Array.from({ length: Math.ceil(bars / BARS_PER_LINE) }, (_, line) =>
    `| ${cells.slice(line * BARS_PER_LINE, (line + 1) * BARS_PER_LINE).join(" | ")} |`);
}

/** Chord names at their share of the width of the words below, at least one space apart. */
function chordLine(chords: FlashSheetSection["chords"], start: number, end: number, width: number): string {
  return chords.reduce((line, { name, bar }) => {
    const column = Math.floor((bar - start) / (end - start) * width);
    return line.padEnd(Math.max(column, line ? line.length + 1 : 0)) + name;
  }, "");
}

/** The bars of a section are shared out to its lines in whole numbers. */
function sungLines({ bars, chords }: FlashSheetSection, words: string[]): string[] {
  const isSung = (line: string) => Boolean(line.trim()) && !isHeading(line);
  const count = words.filter(isSung).length;
  const share = (line: number) => Math.round(line * bars / count);
  let sung = 0;
  return words.flatMap(line => {
    if (!isSung(line)) return [line];
    const start = share(sung), end = share(++sung);
    const above = chords.filter(chord => chord.bar >= start && chord.bar < end);
    return above.length ? [chordLine(above, start, end, columns(line).length), line] : [line];
  });
}

/**
 * Chords in bars above the words of their section. Used when score and lyrics have different sections,
 * so it finds the next section of the same name and leaves everything else as it is.
 */
function separateSections(sections: FlashSheetSection[], lyrics: string, heading: (name: string) => string[]): string[][] {
  const bars = (section: FlashSheetSection) => [...heading(section.name), ...barLines(section)];
  const blocks = lyrics ? lyricBlocks(lyrics) : [];
  if (blocks.length === 1 && !blocks[0].kind) return [...sections.map(bars), blocks[0].text.split("\n")];
  const rest = [...sections];
  const sung = blocks.flatMap(block => {
    const lines = block.text.split("\n"), found = rest.findIndex(section => isSameSection(block, section.name));
    if (!block.kind || found < 0) return [lines];
    const skipped = rest.splice(0, found), [section] = rest.splice(0, 1);
    return [...skipped.map(bars), [lines[0], ...barLines(section), ...lines.slice(1)]];
  });
  return [...sung, ...rest.map(bars)];
}

/** A sheet to play from as plain text: chord names above the lyrics, for a font with a fixed width. */
export function chordSheet({ sections }: FlashChordSheet, words: string, { header, section: label }: SheetLabels): string {
  const lyrics = words.normalize("NFC").replace(/\r\n?/g, "\n").replace(/\t/g, " ").replace(/ +$/gm, "").trim();
  const heading = (name: string) => name ? [`[${label(name)}]`] : [];
  const matched = lyrics ? matchLyrics(lyrics, sections.map(section => section.name)) : undefined;
  const parts = matched ? sections.map((section, index) => {
    const closing = index === sections.length - 1 ? matched.closing : undefined;
    const text = [matched.blocks[index], closing].flatMap(block => block ? [block.text] : []).join("\n\n").split("\n");
    if (text.every(line => !line.trim() || isHeading(line))) return [...(text[0] ? text : heading(section.name)), ...barLines(section)];
    return sungLines(section, text);
  }) : separateSections(sections, lyrics, heading);
  return [header, ...parts].map(lines => lines.join("\n")).join("\n\n") + "\n";
}
