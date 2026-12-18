import { afterEach, expect, it, vi } from "vitest";
import { randomBelow } from "./index";
import { countTexts, oneOf, textAt } from "./phrase";

afterEach(() => { vi.restoreAllMocks(); });

it("maps every index to one text and weights branches by their continuations", () => {
  const phrase = oneOf(["a", oneOf("1", "2", "3"), oneOf("x", "y")], "b");
  const texts = Array.from({ length: Number(countTexts(phrase)) }, (_, index) => textAt(phrase, BigInt(index)));
  expect(texts.sort()).toEqual(["a1x", "a1y", "a2x", "a2y", "a3x", "a3y", "b"]);
  expect(() => textAt(phrase, countTexts(phrase))).toThrow(RangeError);
});

it("rejects Web Crypto candidates outside the range instead of folding them back", () => {
  const candidates = [0b111, 0b101, 0b1010];
  const draw = vi.spyOn(crypto, "getRandomValues").mockImplementation(bytes => {
    (bytes as Uint8Array)[0] = candidates.shift()!;
    return bytes;
  });
  expect(randomBelow(5n)).toBe(2n);
  expect(draw).toHaveBeenCalledTimes(3);
});

it("uses every requested bit of a limit beyond 128 bits", () => {
  vi.spyOn(crypto, "getRandomValues").mockImplementation(bytes => { (bytes as Uint8Array).fill(255); return bytes; });
  expect(randomBelow(1n << 129n)).toBe((1n << 129n) - 1n);
});
