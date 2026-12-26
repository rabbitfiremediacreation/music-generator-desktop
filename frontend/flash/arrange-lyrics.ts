import { matchLyrics } from "./lyric-sections";

/**
 * The lyrics in the new order of the score sections, or undefined if any section is in doubt.
 * An outro without a section of its own is sung at the end of the last one, so that has to stay last.
 */
export function arrangeLyrics(lyrics: string, sections: string[], order: number[]): string | undefined {
  const matched = matchLyrics(lyrics, sections);
  if (!matched || (matched.closing && order.at(-1) !== sections.length - 1)) return undefined;
  return [...order.map(index => matched.blocks[index]), matched.closing].flatMap(block => block ? [block.text] : []).join("\n\n");
}
