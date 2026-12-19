// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act, cleanup, renderHook } from "@testing-library/react";
import { nextCharacter, type CyberCharacter, type CyberRotation } from "../../cybertek/settings";
import { useRotation } from "./useRotation";

interface Props { chosen: CyberCharacter; rotation: CyberRotation; song?: string }
const start = (props: Props) => renderHook(({ chosen, rotation, song }: Props) => useRotation(chosen, nextCharacter, rotation, song), { initialProps: props });

beforeEach(() => { vi.useFakeTimers(); });
afterEach(() => { cleanup(); vi.useRealTimers(); });

it("changes with every new song and goes round the cast", () => {
  const { result, rerender } = start({ chosen: "bassist", rotation: "song" });
  expect(result.current).toBe("bassist");
  for (const [song, expected] of [["a", "samurai"], ["a", "samurai"], ["b", "netrunner"]]) {
    rerender({ chosen: "bassist", rotation: "song", song });
    expect(result.current).toBe(expected);
  }
});

it("changes every minute and starts over with a new choice", () => {
  const { result, rerender } = start({ chosen: "dj", rotation: "minute" });
  act(() => { vi.advanceTimersByTime(120_000); });
  expect(result.current).toBe("bassist");
  rerender({ chosen: "netrunner", rotation: "minute" });
  expect(result.current).toBe("netrunner");
});

it.each([["dj", "off"], ["none", "minute"]] as const)("keeps %s with rotation %s", (chosen, rotation) => {
  const { result, rerender } = start({ chosen, rotation });
  act(() => { vi.advanceTimersByTime(180_000); });
  rerender({ chosen, rotation, song: "a" });
  expect(result.current).toBe(chosen);
});
