const wide = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}\u3000-\u303f\uff00-\uff60]/u;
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
