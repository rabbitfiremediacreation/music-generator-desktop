import type { DynamicEqBand, RepairEffect } from "../../stems";

type EffectKind = RepairEffect["kind"];
export type RestorationTool = "spectral" | EffectKind;
export type RepairTool = RestorationTool | "dynamic_eq";
export type { DynamicEqBand };
export { maxEqBands } from "../../stems";

export const repairTools: RepairTool[] = ["spectral", "spectral_filter", "de_click", "de_crackle", "dynamic_eq"];
const repairToolLabels: Record<RepairTool, string> = {
  spectral: "stem_spectral_repair", spectral_filter: "master_spectral",
  de_click: "stem_repair_de_click", de_crackle: "stem_repair_de_crackle", dynamic_eq: "stem_repair_dynamic_eq",
};
export const repairToolLabel = (tool: RepairTool) => repairToolLabels[tool];

export const defaultEqBand: DynamicEqBand = {
  frequency_hz: 2500, threshold_db: -24, reduction_db: 6, q: 1.5,
};

export const defaultRepairEffects: Record<EffectKind, RepairEffect> = {
  de_click: { kind: "de_click", sensitivity: 50 },
  de_crackle: { kind: "de_crackle", sensitivity: 50 },
  spectral_filter: { kind: "spectral_filter", strength: "gentle" },
};

export const dynamicEqFrequency = [40, 18000, 1] as const;
export const dynamicEqBandwidth = [.3, 12, .1] as const;
export const dynamicEqReduction = [1, 24, .1] as const;
export const clampEq = (value: number, [min, max]: readonly [number, number, number]) => Math.max(min, Math.min(max, value));
