import { describe, expect, it } from "vitest";
import { defaultTrack } from "../../../stems";
import { drumTarget, placeDrumLayer } from "./placement";

const layer = { role: "layer_new", name: "Drums · 808 Punch" };
const tracks = [defaultTrack("drums"), defaultTrack("bass")];

describe("placeDrumLayer", () => {
  it("plays the rendered drums instead of the source track when replacing", () => {
    const placed = placeDrumLayer(tracks, "drums", { layer, blend: "replace", editing: false });
    expect(placed.map(track => [track.role, track.replacement])).toEqual([["drums", "layer_new"], ["bass", undefined]]);
  });

  it("adds the rendered drums as their own track when layering", () => {
    const placed = placeDrumLayer(tracks, "drums", { layer, blend: "layer", editing: false });
    expect(placed.slice(0, 2)).toEqual(tracks);
    expect(placed[2]).toEqual({ ...defaultTrack("layer_new"), name: "Drums · 808 Punch" });
  });

  it("updates the edited track in place, even for a layered drum track", () => {
    const layered = [...tracks, defaultTrack("layer_old")];
    const placed = placeDrumLayer(layered, "layer_old", { layer, blend: "layer", editing: true });
    expect(placed).toHaveLength(3);
    expect(placed[2]).toMatchObject({ role: "layer_old", replacement: "layer_new" });
  });
});

describe("drumTarget", () => {
  it("edits what the track plays and offers new drums only on the drum stem", () => {
    const sessions = new Set(["layer_drums"]);
    expect(drumTarget({ ...defaultTrack("drums"), replacement: "layer_drums" }, sessions)).toEqual({ role: "layer_drums", editing: true });
    expect(drumTarget(defaultTrack("drums"), sessions)).toEqual({ role: "drums", editing: false });
    expect(drumTarget({ ...defaultTrack("drums"), replacement: "layer_fixed" }, sessions)).toEqual({ role: "layer_fixed", editing: false });
    expect(drumTarget(defaultTrack("bass"), sessions)).toBeUndefined();
    expect(drumTarget(defaultTrack("layer_drums"), sessions)).toEqual({ role: "layer_drums", editing: true });
  });
});
