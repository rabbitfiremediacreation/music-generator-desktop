const synonyms: Record<string, string> = { refrain: "chorus", strophe: "verse", zwischenspiel: "interlude" };
/** Sections that usually have no words. Any other section without lyrics means that the two do not match. */
const wordless = new Set(["intro", "interlude", "outro"]);

interface Section { kind: string; number?: string }
export interface Block extends Section { text: string }

/** `[Final Chorus - loud]`, `[Chorus 2]` and `chorus` are the same kind of section. */
function readSection(name: string): Section {
  const label = name.toLowerCase().split(/\s[-–—]\s|:/)[0];
  const words = label.replace(/\b(final|last)\b/g, "").replace(/[^\p{L}]/gu, "");
  return { kind: Object.hasOwn(synonyms, words) ? synonyms[words] : words, number: label.match(/\d+/)?.[0] };
}

/** Numbers count only where both sides give one. */
const isSame = (block: Section | undefined, section: Section) =>
  block?.kind === section.kind && (!block.number || !section.number || block.number === section.number);

export const isSameSection = (block: Block, name: string) => isSame(block, readSection(name));

/** Lyrics split at lines such as `[Verse 1]`. Words before the first one belong to no section, so their kind is empty. */
export function lyricBlocks(lyrics: string): Block[] {
  const texts = lyrics.trim().split(/^(?=[ \t]*\[[^\]\n]+\][ \t]*$)/m);
  return texts.map(text => {
    const name = text.trimStart().startsWith("[") ? text.slice(text.indexOf("[") + 1, text.indexOf("]")) : "";
    return { ...readSection(name), text: text.trim() };
  });
}

export interface MatchedLyrics {
  /** The words of each score section, undefined for a section without any. */
  blocks: (Block | undefined)[];
  /** An outro without a section of its own. It is sung at the end of the last section. */
  closing?: Block;
}

/** Assign the lyrics to the score sections in order, or return undefined if any section is in doubt. */
export function matchLyrics(lyrics: string, sections: string[]): MatchedLyrics | undefined {
  const rest = lyricBlocks(lyrics), parts = sections.map(readSection);
  if (!rest[0].kind) return undefined;
  const closing = rest.at(-1)?.kind === "outro" && !parts.some(part => part.kind === "outro") ? rest.pop() : undefined;
  const sung = new Set(rest.map(block => block.kind));
  const blocks = parts.map(({ kind }) => sung.has(kind) ? rest.shift() : undefined);
  const matches = !rest.length && parts.every((part, index) => sung.has(part.kind) ? isSame(blocks[index], part) : wordless.has(part.kind));
  return matches ? { blocks, closing } : undefined;
}
