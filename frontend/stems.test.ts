import { expect, it } from "vitest";
import { defaultMix } from "./stems";

it("starts the mixer with overlapping stems muted without excluding their WAVs from export", () => {
  const mix = defaultMix({
    frames: 44_100,
    roles: ["vocal", "lead-vocal", "back-vocal", "saxophone", "residual"],
    muted_roles: ["vocal"],
  });

  expect(mix.tracks.filter(track => track.mute).map(track => track.role)).toEqual(["vocal"]);
  expect(mix.tracks.filter(track => track.export)).toHaveLength(5);
});
