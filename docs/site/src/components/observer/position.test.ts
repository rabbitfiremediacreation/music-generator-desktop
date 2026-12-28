import { afterEach, describe, expect, it, vi } from "vitest";
import { chapter } from "./chapter";
import { movement } from "../../../../../frontend/observer/movement";
import { chapterIndex, settle } from "./position";
import type { Input } from "../../../../../frontend/observer/behavior";

const input: Input = { activity: "idle", level: "alive", elapsed: 4, progress: 0, seed: 2026, pointer: [0, 0], sound: 0 };

afterEach(() => vi.useRealTimers());

describe("continuous archive", () => {
  it("uses a dead band when reversing at the reading line", () => {
    expect(chapterIndex([-300, 455], 0, 500, 60)).toBe(0);
    expect(chapterIndex([-300, 410], 0, 500, 60)).toBe(1);
    expect(chapterIndex([-300, 535], 1, 500, 60)).toBe(1);
    expect(chapterIndex([-300, 565], 1, 500, 60)).toBe(0);
  });

  it("skips intermediate chapters and cancels pending visits on disconnect", () => {
    vi.useFakeTimers();
    const enter = vi.fn();
    const position = settle(enter);
    for (const index of [1, 4, 7, 8]) {
      position.scroll(index);
      vi.advanceTimersByTime(110);
    }
    expect(enter).not.toHaveBeenCalled();
    vi.advanceTimersByTime(150);
    expect(enter).toHaveBeenCalledExactlyOnceWith(8);
    position.scroll(1);
    position.stop();
    vi.runAllTimers();
    expect(enter).toHaveBeenCalledTimes(1);
  });

  it("keeps the light, angle and camera continuous even when interrupted", () => {
    const move = movement(true);
    let before = move(chapter("create", input), .06);
    for (const id of ["mix", "master", "remix", "themes", "mcp", "engines", "offline", "book", "download", "create", ""]) {
      const pose = move(chapter(id, input), 1 / 15);
      expect(pose.distance).toBe(before.distance);
      expect(pose.focusY).toBe(before.focusY);
      expect(Math.abs(before.light - pose.light)).toBeLessThan(.17);
      expect(pose.aperture).toBeGreaterThanOrEqual(.16);
      expect(Math.abs(before.yaw - pose.yaw)).toBeLessThan(.5);
      expect(pose.clip).not.toBe("flicker");
      before = pose;
    }
  });
});
