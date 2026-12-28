import { describe, expect, it } from "vitest";
import type { Input } from "../../../../../frontend/observer/behavior";
import { chapter } from "./chapter";

const input: Input = { activity: "idle", level: "alive", elapsed: 0, progress: 0, seed: 2026, pointer: [0, 0], sound: 0 };
const after = (id: string, elapsed = 6) => chapter(id, { ...input, elapsed });

describe("website chapters", () => {
  it("opens the chest and takes the letter back from the shelf", () => {
    expect(after("create").light).toBeGreaterThan(after("create", 0).light);
    expect(after("remix", 0).file).toBe(1);
    expect(after("remix").file).toBe(0);
    expect(after("remix").letter).toBe(1);
  });

  it.each(["mix", "master"])("responds to sound in %s", id => {
    const loud = chapter(id, { ...input, sound: .9 });
    expect(loud.pulse).toBe(.9);
    expect(loud.light).toBeGreaterThan(after(id).light);
    expect(loud.tension).toBeGreaterThan(after(id).tension);
  });

  it("lowers the hand and lights the chest when the letter opens", () => {
    const opened = chapter("download", { ...input, elapsed: 4 }, true);
    expect(opened.time).toBe(0);
    expect(opened.light).toBeGreaterThan(after("download").light);
  });

  it("turns, reaches, wakes, sits, writes and meets the glass", () => {
    expect(after("themes").yaw).toBeGreaterThan(after("themes", 0).yaw);
    expect(["mcp", "engines", "offline", "book", "download"].map(id => after(id).clip))
      .toEqual(["reach", "wake", "stand-to-sit", "write", "wall"]);
    expect(after("mcp").letter).toBe(0);
    expect(after("download").distance).toBeLessThan(after("book").distance);
  });
});
