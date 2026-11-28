import { defaultDetection, padIndex, type DrumBlend, type DrumKit, type DrumPad, type DrumSession, type PadSettings, type SampleRef } from "../../../drums";

/** Copy `kit` with one pad's settings patched. */
export function updatePad(kit: DrumKit, pad: DrumPad, patch: Partial<PadSettings>): DrumKit {
  const index = padIndex(pad);
  const pads = kit.pads.map((settings, other) => other === index ? { ...settings, ...patch } : settings);
  return { ...kit, pads: pads as DrumKit["pads"] };
}

/** Factory kits are read-only presets; saving one stores a copy under a new id. */
export function isFactoryKit(kit: DrumKit) {
  return kit.id.startsWith("builtin-");
}

export function sampleName(sample: SampleRef) {
  return "builtin" in sample ? sample.builtin.split("/").pop() ?? sample.builtin : `WAV ${sample.custom.slice(0, 8)}`;
}

export function newSession(sourceRole: string, kit: DrumKit, blend: DrumBlend): DrumSession {
  return { version: 1, source_role: sourceRole, blend, detection: defaultDetection, hits: [], kit, offset_ms: 0, output_db: -6 };
}
