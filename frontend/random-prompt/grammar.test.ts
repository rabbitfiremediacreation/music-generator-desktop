import { expect, it } from "vitest";
import * as arrangement from "./arrangement";
import { INSTRUMENTAL_PROMPT, VOCAL_PROMPT } from "./grammar";
import { PALETTES } from "./palettes";
import { countTexts, isSequence, textAt, type Phrase } from "./phrase";

const MODES = [["instrumental", INSTRUMENTAL_PROMPT], ["vocal", VOCAL_PROMPT]] as const;

/** Return every text a phrase can start with, up to its first decision. */
function heads(phrase: Phrase): string[] {
  if (typeof phrase === "string") return [phrase];
  if (!isSequence(phrase)) return phrase.oneOf.flatMap(heads);
  const [first, ...rest] = phrase;
  return typeof first === "string" && rest.length > 0 ? heads(rest).map(head => first + head) : heads(first);
}

/**
 * Find alternatives that could produce the same text.
 * If no alternative starts with another one, reading a text from left to right reveals every decision.
 * By induction the grammar then has exactly as many distinct texts as derivations.
 */
function ambiguities(phrase: Phrase): string[] {
  if (typeof phrase === "string") return [];
  if (isSequence(phrase)) return phrase.flatMap(ambiguities);
  const sorted = phrase.oneOf.flatMap((alternative, branch) => [...new Set(heads(alternative))].map(head => ({ head, branch })))
    .sort((left, right) => left.head < right.head ? -1 : left.head > right.head ? 1 : 0);
  const clashes = sorted.flatMap((entry, index) => sorted.slice(index + 1)
    .filter(other => other.branch !== entry.branch && other.head.startsWith(entry.head)).map(other => `${entry.head} | ${other.head}`));
  return [...clashes, ...phrase.oneOf.flatMap(ambiguities)];
}

function literals(phrase: Phrase): string[] {
  if (typeof phrase === "string") return [phrase];
  return (isSequence(phrase) ? phrase : phrase.oneOf).flatMap(literals);
}

function longest(phrase: Phrase): number {
  if (typeof phrase === "string") return phrase.length;
  if (isSequence(phrase)) return phrase.reduce((sum, part) => sum + longest(part), 0);
  return Math.max(...phrase.oneOf.map(longest));
}

/** Spread fixed indices across the whole grammar. */
function samples(phrase: Phrase, amount: number): string[] {
  const count = countTexts(phrase);
  return Array.from({ length: amount }, (_, index) => textAt(phrase, (BigInt(index) * count / BigInt(amount) + 0x9e3779b97f4a7c15f39cc0605cedc834n * BigInt(index + 1)) % count));
}

it("reports alternatives that make derivations collide", () => {
  expect(ambiguities({ oneOf: ["piano", ["pi", { oneOf: ["ano", "ccolo"] }]] })).toEqual(["piano | piano"]);
  expect(ambiguities({ oneOf: ["piano", "piano trio"] })).toEqual(["piano | piano trio"]);
});

// 2^128 equally likely, distinct texts limit the probability of any single prompt to 2^-128.
it.each(MODES)("offers at least 2^128 distinct %s prompts", (_, grammar) => {
  expect(ambiguities(grammar)).toEqual([]);
  expect(countTexts(grammar)).toBeGreaterThanOrEqual(1n << 128n);
});

// The catalogue was measured with the real tokenizers: at most 117 T5 tokens (Mimetic A0 adds 8 for tempo and bars plus an end token)
// and 118 MusicCoCa tokens (Magenta RealTime 2), both within 128. Measure again before raising this limit.
it.each(MODES)("keeps the longest %s prompt within the measured length", (_, grammar) => {
  expect(longest(grammar)).toBeLessThanOrEqual(551);
});

it("keeps instrumental prompts free of vocal instructions", () => {
  const vocal = /\b(vocals?|voices?|sing(s|er|ers|ing)?|sung|lyrics?|choirs?|chorus|chant(s|ing)?|humming|rasp|diction|words?|verses?|speak(ing)?|spoken|whisper\w*|man|woman)\b/i;
  expect(literals(INSTRUMENTAL_PROMPT).filter(text => vocal.test(text))).toEqual([]);
  expect(samples(VOCAL_PROMPT, 20).every(text => / sings .* The chorus /.test(text))).toBe(true);
});

it("gives every palette the same share of the prompts", () => {
  const sizes = PALETTES.map(palette => Object.entries(palette).map(([name, list]) => `${name}:${list.length}`).join());
  expect(new Set(sizes).size).toBe(1);
});

it("never assigns one instrument to two roles", () => {
  for (const { genres, leads, soloists, layers } of PALETTES) {
    const instruments = [...leads, ...soloists, ...layers];
    expect(instruments.filter((name, index) => instruments.indexOf(name) !== index), genres[0]).toEqual([]);
  }
});

it("uses each descriptive word for one musical decision only", () => {
  const shared = new Set(("a an the with in on of to and by at as over for from into out between under down one two three four each every few many no not only new half "
    + "chord chords note notes beat beats bar motif bass drum drums phrases melody lead instruments").split(" "));
  const { CALM, DRIVING, VOICES, BACKINGS, VOICE_TIMBRES, VOCAL_PHRASINGS, SOLO_TIMBRES, SOLO_PHRASINGS, SOLO_PLACEMENTS, ...common } = arrangement;
  for (const mood of [CALM, DRIVING]) for (const mode of [
    { VOICES, BACKINGS, VOICE_TIMBRES, VOCAL_PHRASINGS }, { SOLO_TIMBRES, SOLO_PHRASINGS, SOLO_PLACEMENTS },
  ]) {
    const decisions = new Map<string, Set<string>>();
    for (const [name, list] of Object.entries({ ...mood, ...mode, ...common })) {
      for (const word of list.join(" ").toLowerCase().split(/[ -]/)) {
        if (!shared.has(word)) decisions.set(word, (decisions.get(word) ?? new Set()).add(name));
      }
    }
    expect([...decisions].filter(([, names]) => names.size > 1).map(([word, names]) => `${word}: ${[...names].join()}`)).toEqual([]);
  }
});

it("keeps the article before grooves and contours correct", () => {
  expect([...arrangement.CALM.grooves, ...arrangement.DRIVING.grooves, ...arrangement.CONTOURS].filter(word => /^[aeiou]/.test(word))).toEqual([]);
});

// Read this file when the vocabulary changes: it is the fixed sample for clarity, contradictions and repetition.
it("matches the fixed reading sample", async () => {
  const text = MODES.map(([mode, grammar]) => `# ${mode}\n\n${samples(grammar, 16).join("\n\n")}\n`).join("\n");
  await expect(text).toMatchFileSnapshot("./reading-sample.txt");
});
