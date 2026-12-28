import { describe, expect, it } from "vitest";
import { activities, observe, type Input } from "./behavior";
import { budget } from "./stage";

const base: Input = {
  activity: "idle", level: "alive", progress: 0, sound: 0, seed: 2026, elapsed: 0, pointer: [0, 0],
};
function pose(override: Partial<Input>) {
  return observe({ ...base, ...override });
}

describe("archive cues", () => {
  it("samples idle gestures independently of frame rate", () => {
    const sample = (seed: number) => Array.from({ length: 60 }, (_, i) => pose({ elapsed: i * 42 + 20, seed }).cue);
    const first = sample(2026);
    sample(22);
    expect(sample(2026)).toEqual(first);
    expect(sample(23)).not.toEqual(first);
    expect(first).toContain("walk");
    expect(first).toContain("write");
  });
  it("spaces idle visits by ten to twenty minutes and suppresses them during work", () => {
    let last = 0;
    const visits = new Set<string>();
    for (let cycle = 0; cycle < 600; cycle++) {
      const elapsed = cycle * 42 + 21;
      const { cue } = pose({ elapsed });
      if (cue !== "glass" && cue !== "stare") continue;
      visits.add(cue);
      expect(elapsed - last).toBeGreaterThanOrEqual(600);
      expect(elapsed - last).toBeLessThanOrEqual(1200);
      expect(pose({ elapsed, level: "still" }).cue).toBe("breathe");
      expect(pose({ elapsed: elapsed - 6 }).distance).toBeGreaterThan(pose({ elapsed }).distance);
      for (const activity of ["writing", "generating", "error", "playing"] as const) {
        expect(pose({ elapsed, activity }).cue).toBe(activity);
      }
      last = elapsed;
    }
    expect(last).toBeGreaterThan(24000);
    expect(visits.size).toBe(2);
    expect(pose({ elapsed: 21, pointer: [1, 0] }).gazeX).toBeGreaterThan(0);
    expect(["glass", "stare"]).toContain(pose({ elapsed: 189, level: "eerie" }).cue);
  });
  it("varies the first visit across idle runs while preserving deterministic replay", () => {
    const visits = (idleRun: number) => Array.from({ length: 28 }, (_, cycle) =>
      pose({ idleRun, elapsed: cycle * 42 + 20 }).cue).filter(cue => cue === "glass" || cue === "stare");
    const sequence = Array.from({ length: 30 }, (_, run) => visits(run));
    expect(new Set(sequence.flat()).size).toBe(2);
    expect(visits(10)).toEqual(sequence[10]);
  });
  it("clamps progress and tightens the cables as the core brightens", () => {
    const job = (progress: number) => pose({ activity: "generating", progress });
    expect(job(-1)).toEqual(job(0));
    expect(job(2)).toEqual(job(1));
    for (const key of ["aperture", "light", "tension"] as const) {
      expect(job(0)[key]).toBeLessThan(job(.5)[key]);
      expect(job(.5)[key]).toBeLessThan(job(1)[key]);
    }
    expect(budget({ ...base, busy: true })).toBe(8);
    expect(budget({ ...base, activity: "generating" })).toBeLessThan(budget(base));
  });
  it("links only playback to the waveform", () => {
    expect(pose({ sound: 1 }).pulse).toBe(0);
    expect(pose({ activity: "playing", sound: .8 }).light).toBeGreaterThan(pose({ activity: "playing" }).light);
  });
  it("files, submerges and retrieves the letter", () => {
    expect(pose({ activity: "done", elapsed: 5 }).file).toBe(1);
    expect(pose({ activity: "trash", elapsed: 5 }).letter).toBe(0);
    expect(pose({ activity: "restore", elapsed: 5 }).letter).toBe(1);
  });
  it("recovers from faults, closes on cancel and wakes nearer the glass", () => {
    expect(pose({ activity: "error", elapsed: 3 }).clip).toBe("reset");
    expect(pose({ activity: "cancel", elapsed: 3 }).aperture).toBe(0);
    expect(pose({ activity: "back", elapsed: 8 }).distance).toBeLessThan(pose({ activity: "away" }).distance);
  });
  it("has a finite pose for every activity", () => {
    for (const activity of activities) {
      const values = Object.values(pose({ activity, elapsed: 12 }));
      expect(values.every(value => typeof value === "string" || Number.isFinite(value))).toBe(true);
    }
  });
});
