const synonyms: Record<string, string> = { refrain: "chorus", strophe: "verse", zwischenspiel: "interlude" };
/** Sections that usually have no words. Any other section without lyrics means that the two do not match. */
const wordless = new Set(["intro", "interlude", "outro"]);

interface Section { kind: string; number?: string }
interface Block extends Section { text: string }

/** `[Final Chorus - loud]`, `[Chorus 2]` and `chorus` are the same kind of section. */
function readSection(name: string): Section {
  const label = name.toLowerCase().split(/\s[-–—]\s|:/)[0];
  const words = label.replace(/\b(final|last)\b/g, "").replace(/[^\p{L}]/gu, "");
  return { kind: Object.hasOwn(synonyms, words) ? synonyms[words] : words, number: label.match(/\d+/)?.[0] };
}

/** Numbers count only where both sides give one. */
const isSame = (block: Section | undefined, section: Section) =>
  block?.kind === section.kind && (!block.number || !section.number || block.number === section.number);

/** Lyrics split at lines such as `[Verse 1]`. Words before the first one belong to no section. */
function lyricBlocks(lyrics: string): Block[] | undefined {
  const texts = lyrics.trim().split(/^(?=[ \t]*\[[^\]\n]+\][ \t]*$)/m);
  if (!texts[0].trimStart().startsWith("[")) return undefined;
  return texts.map(text => ({ ...readSection(text.slice(text.indexOf("[") + 1, text.indexOf("]"))), text: text.trim() }));
}

/**
 * The lyrics in the new order of the score sections, or undefined if any section is in doubt.
 * An outro without a section of its own is sung at the end of the last one, so that has to stay last.
 */
export function arrangeLyrics(lyrics: string, sections: string[], order: number[]): string | undefined {
  const blocks = lyricBlocks(lyrics), parts = sections.map(readSection);
  if (!blocks) return undefined;
  const closing = blocks.at(-1)?.kind === "outro" && !parts.some(part => part.kind === "outro") ? blocks.pop() : undefined;
  if (closing && order.at(-1) !== sections.length - 1) return undefined;
  const sung = new Set(blocks.map(block => block.kind)), rest = [...blocks];
  const texts = parts.map(({ kind }) => sung.has(kind) ? rest.shift() : undefined);
  const matches = !rest.length && parts.every((part, index) => sung.has(part.kind) ? isSame(texts[index], part) : wordless.has(part.kind));
  if (!matches) return undefined;
  return [...order.map(index => texts[index]), closing].flatMap(block => block ? [block.text] : []).join("\n\n");
}
