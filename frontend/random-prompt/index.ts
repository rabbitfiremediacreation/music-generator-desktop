import { INSTRUMENTAL_PROMPT, VOCAL_PROMPT } from "./grammar";
import { countTexts, textAt } from "./phrase";

/** Draw a uniform integer in [0, limit) from Web Crypto, rejecting candidates outside the range. */
export function randomBelow(limit: bigint): bigint {
  const bits = (limit - 1n).toString(2).length;
  const bytes = new Uint8Array(Math.ceil(bits / 8));
  for (;;) {
    crypto.getRandomValues(bytes);
    const candidate = BigInt.asUintN(bits, bytes.reduce((value, byte) => (value << 8n) | BigInt(byte), 0n));
    if (candidate < limit) return candidate;
  }
}

/** Pick one complete music description; every text of the chosen mode is equally likely. */
export function randomPrompt(instrumental: boolean): string {
  const grammar = instrumental ? INSTRUMENTAL_PROMPT : VOCAL_PROMPT;
  return textAt(grammar, randomBelow(countTexts(grammar)));
}
