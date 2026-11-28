import { describe, expect, it } from "vitest";
import { clampView, frameAt, laneAt, laneOrder, positionOf } from "./lanes";

describe("lane layout", () => {
  it("stacks lanes like a spectrogram: hats on top, kick at the bottom", () => {
    expect(laneOrder).toEqual(["open_hat", "closed_hat", "snare", "kick"]);
    expect(laneAt(0)).toBe("open_hat");
    expect(laneAt(.3)).toBe("closed_hat");
    expect(laneAt(.99)).toBe("kick");
    expect(laneAt(1.5)).toBe("kick");
    expect(laneAt(-1)).toBe("open_hat");
  });

  it("converts between horizontal positions and project frames", () => {
    const view = { first: 1000, span: 400 };
    expect(frameAt(.5, view)).toBe(1200);
    expect(positionOf(1100, view)).toBeCloseTo(.25);
  });

  it("keeps the view inside the project", () => {
    expect(clampView(-50, 400, 1000)).toEqual({ first: 0, span: 400 });
    expect(clampView(900, 400, 1000)).toEqual({ first: 600, span: 400 });
    expect(clampView(10, 4000, 1000)).toEqual({ first: 0, span: 1000 });
  });
});
