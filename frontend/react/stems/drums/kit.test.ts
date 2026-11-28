import { describe, expect, it } from "vitest";
import type { DrumKit, PadSettings } from "../../../drums";
import { isFactoryKit, newSession, sampleName, updatePad } from "./kit";

const pad = (name: string): PadSettings => ({
  sample: { builtin: `tr808-fischer/${name}` }, tune: 0, decay: 1, gain_db: 0, pan: 0, velocity: 1, choke: false,
});
const kit: DrumKit = { id: "builtin-808-punch", name: "808 Punch", pads: [pad("bd"), pad("sd"), pad("ch"), pad("oh")] };

describe("drum kits", () => {
  it("changes one pad and leaves the others untouched", () => {
    const tuned = updatePad(kit, "snare", { tune: -3 });
    expect(tuned.pads[1].tune).toBe(-3);
    expect(tuned.pads[0]).toBe(kit.pads[0]);
    expect(kit.pads[1].tune).toBe(0);
  });

  it("tells factory kits from saved ones", () => {
    expect(isFactoryKit(kit)).toBe(true);
    expect(isFactoryKit({ ...kit, id: "0123456789abcdef0123456789abcdef" })).toBe(false);
  });

  it("names samples by file for factory sounds and by digest for imports", () => {
    expect(sampleName({ builtin: "tr808-fischer/bd5025" })).toBe("bd5025");
    expect(sampleName({ custom: "a1b2c3d4e5f60718".padEnd(64, "0") })).toBe("WAV a1b2c3d4");
  });

  it("starts a session with neutral offset and a little headroom", () => {
    expect(newSession("drums", kit, "layer")).toEqual({
      version: 1, source_role: "drums", blend: "layer", detection: { sensitivity: [50, 50, 50, 50] },
      hits: [], kit, offset_ms: 0, output_db: -6,
    });
  });
});
