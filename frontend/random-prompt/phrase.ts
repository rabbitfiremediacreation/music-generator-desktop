/** Grammar data: a literal text, a sequence of phrases, or a choice between alternatives. */
export type Phrase = string | readonly Phrase[] | { readonly oneOf: readonly Phrase[] };

export const oneOf = (...alternatives: readonly Phrase[]): Phrase => ({ oneOf: alternatives });

export function isSequence(phrase: Phrase): phrase is readonly Phrase[] {
  return Array.isArray(phrase);
}

/** Count the derivations of a phrase. */
export function countTexts(phrase: Phrase): bigint {
  if (typeof phrase === "string") return 1n;
  if (isSequence(phrase)) return phrase.reduce((product, part) => product * countTexts(part), 1n);
  return phrase.oneOf.reduce((sum, alternative) => sum + countTexts(alternative), 0n);
}

/**
 * Return the text at an index in [0, countTexts(phrase)).
 * A uniform index therefore weights every branch by its number of valid continuations.
 */
export function textAt(phrase: Phrase, index: bigint): string {
  if (typeof phrase === "string") return phrase;
  if (isSequence(phrase)) {
    let rest = index;
    return phrase.map(part => {
      const count = countTexts(part);
      const text = textAt(part, rest % count);
      rest /= count;
      return text;
    }).join("");
  }
  let rest = index;
  for (const alternative of phrase.oneOf) {
    const count = countTexts(alternative);
    if (rest < count) return textAt(alternative, rest);
    rest -= count;
  }
  throw new RangeError("The text index is outside the grammar");
}
