const wide = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}\u3000-\u30ff\uff00-\uff60]/u;
const note = "[A-H][#b♯♭]?";
const chord = new RegExp(`^(?:N\\.?C\\.?|${note}(?:maj|min|dim|aug|sus|add|no|[mM\\d#b♯♭+°øΔ(),-])*(?:/${note})?)$`);

/** The characters of a line by column. A wide character such as a kanji takes two columns, the second one is empty. */
export const columns = (line: string): string[] =>
  [...line.normalize("NFC")].flatMap(character => wide.test(character) ? [character, ""] : [character]);

/** A line such as `[Verse 1]`. */
export const isHeading = (line: string) => /^\s*\[[^\]]+\]\s*$/.test(line);

/** A line with nothing but chord names. */
export const isChordLine = (line: string) => Boolean(line.trim()) && line.trim().split(/\s+/).every(word => chord.test(word));

/** Words that are sung, and so can have chords above them. */
export const isWords = (line: string) => Boolean(line.trim()) && !isHeading(line) && !isChordLine(line);

/** Text that starts at a column, for a PDF that sets it with several fonts. */
export interface TextRun { column: number; text: string }

/** The parts of a line. Every wide character stands alone, because it is narrower than its two columns. */
export function textRuns(line: string): TextRun[] {
  const runs: TextRun[] = [];
  columns(line).forEach((character, column, all) => {
    if (!character) return;
    const isWide = all[column + 1] === "", followsWide = !column || all[column - 1] === "";
    if (isWide || followsWide) runs.push({ column, text: character });
    else runs[runs.length - 1].text += character;
  });
  return runs;
}
