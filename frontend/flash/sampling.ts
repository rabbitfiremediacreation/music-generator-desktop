import type { FlashSampling, FlashStage, FlashStageSampling } from "./types";

export type SamplingValue = keyof FlashStageSampling;

export const samplingStages = ["plan", "abc", "music"] as const satisfies FlashStage[];
/** The model's own values per stage, as the official runtime sets them. */
export const samplingDefaults: Record<FlashStage, Required<FlashStageSampling>> = {
  plan: { temperature: 1, top_k: 30, top_p: 0.9, penalty: 1, window: 0 },
  abc: { temperature: 0.7, top_k: 30, top_p: 0.9, penalty: 1.005, window: 100 },
  music: { temperature: 1, top_k: 100, top_p: 0.95, penalty: 1.2, window: 50 },
};
export const samplingRanges: Record<SamplingValue, { min: number; max: number; step: number }> = {
  temperature: { min: 0.05, max: 2, step: 0.01 },
  top_k: { min: 1, max: 1000, step: 1 },
  top_p: { min: 0.01, max: 1, step: 0.01 },
  penalty: { min: 1, max: 2, step: 0.005 },
  window: { min: 0, max: 100, step: 1 },
};
export const samplingValues = Object.keys(samplingRanges) as SamplingValue[];

export const samplingValue = (sampling: FlashSampling | undefined, stage: FlashStage, name: SamplingValue) =>
  sampling?.[stage]?.[name] ?? samplingDefaults[stage][name];

/** Keep only values that differ from the model's own, so an untouched song sends none. */
export function changedSampling(sampling: FlashSampling | undefined): FlashSampling | undefined {
  const stages = samplingStages.flatMap(stage => {
    const changed = samplingValues.filter(name => samplingValue(sampling, stage, name) !== samplingDefaults[stage][name]);
    return changed.length ? [[stage, Object.fromEntries(changed.map(name => [name, samplingValue(sampling, stage, name)]))]] : [];
  });
  return stages.length ? Object.fromEntries(stages) : undefined;
}

export const withSampling = (sampling: FlashSampling | undefined, stage: FlashStage, patch: FlashStageSampling) =>
  changedSampling({ ...sampling, [stage]: { ...sampling?.[stage], ...patch } });

/** Every mark moves all temperatures by a tenth of their default; the middle is the default itself. */
export const CREATIVITY_MARKS = 5;
const temperatureAt = (stage: FlashStage, creativity: number) =>
  Math.round(samplingDefaults[stage].temperature * (10 + creativity) * 10) / 100;

export const withCreativity = (sampling: FlashSampling | undefined, creativity: number) => changedSampling(Object.fromEntries(
  samplingStages.map(stage => [stage, { ...sampling?.[stage], temperature: temperatureAt(stage, creativity) }])));

/** The mark the temperatures stand for, or `undefined` once they were set one by one. */
export function creativityOf(sampling: FlashSampling | undefined): number | undefined {
  const marks = Array.from({ length: 2 * CREATIVITY_MARKS + 1 }, (_, index) => index - CREATIVITY_MARKS);
  return marks.find(mark => samplingStages.every(stage => samplingValue(sampling, stage, "temperature") === temperatureAt(stage, mark)));
}
