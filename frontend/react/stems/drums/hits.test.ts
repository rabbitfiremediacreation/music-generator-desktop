import { describe, expect, it } from "vitest";
import type { DrumHit } from "../../../drums";
import { hitNear, moveHit, nudgeVelocity, padsAffectedBy, replaceLanes, toggleHit } from "./hits";

const kick = (frame: number, velocity = 1): DrumHit => ({ pad: "kick", frame, velocity });
const snare = (frame: number, velocity = 1): DrumHit => ({ pad: "snare", frame, velocity });

describe("hitNear", () => {
  it("finds the closest hit of the lane inside the tolerance", () => {
    const hits = [kick(100), snare(105), kick(130)];
    expect(hitNear(hits, "kick", 112, 20)).toBe(0);
    expect(hitNear(hits, "kick", 120, 20)).toBe(2);
    expect(hitNear(hits, "snare", 140, 20)).toBe(-1);
  });
});

describe("toggleHit", () => {
  it("removes a nearby hit of the same lane", () => {
    expect(toggleHit([kick(100), snare(100)], "kick", 104, 10, .8)).toEqual([snare(100)]);
  });

  it("adds a hit with the given velocity when the lane is free there", () => {
    expect(toggleHit([snare(100)], "kick", 104, 10, .8)).toEqual([snare(100), kick(104, .8)]);
  });
});

describe("moveHit", () => {
  it("moves a hit to another frame and lane inside the project", () => {
    const hits = [kick(100), snare(200)];
    expect(moveHit(hits, 1, "open_hat", 250, 1000)).toEqual([kick(100), { pad: "open_hat", frame: 250, velocity: 1 }]);
    expect(moveHit(hits, 0, "kick", -20, 1000)[0].frame).toBe(0);
    expect(moveHit(hits, 0, "kick", 5000, 1000)[0].frame).toBe(999);
  });
});

describe("nudgeVelocity", () => {
  it("changes one hit's velocity and keeps it audible and in range", () => {
    expect(nudgeVelocity([kick(1, .5)], 0, .1)[0].velocity).toBeCloseTo(.6);
    expect(nudgeVelocity([kick(1, .98)], 0, .1)[0].velocity).toBe(1);
    expect(nudgeVelocity([kick(1, .1)], 0, -.5)[0].velocity).toBe(.05);
  });
});

describe("re-detection", () => {
  it("lists the lanes a sensitivity change can alter", () => {
    expect(padsAffectedBy("kick")).toEqual(["kick"]);
    expect(padsAffectedBy("snare")).toEqual(["snare", "closed_hat", "open_hat"]);
    expect(padsAffectedBy("closed_hat")).toEqual(["closed_hat", "open_hat"]);
    expect(padsAffectedBy("open_hat")).toEqual(["closed_hat", "open_hat"]);
  });

  it("replaces only the affected lanes and keeps manual edits elsewhere", () => {
    const edited = [kick(10, .3), snare(20)];
    const detected = [kick(11), snare(30), { pad: "closed_hat" as const, frame: 40, velocity: .5 }];
    expect(replaceLanes(edited, detected, ["snare", "closed_hat", "open_hat"])).toEqual([
      kick(10, .3), snare(30), { pad: "closed_hat", frame: 40, velocity: .5 },
    ]);
  });
});
