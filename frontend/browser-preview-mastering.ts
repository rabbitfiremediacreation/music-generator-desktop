import { previewAudio } from "./browser-preview-audio";
import type { MasterPlan, Recordings } from "./mastering/live/types";
import type { MasterDynamicEq, MasterOptions, MasterTrack } from "./mastering/types";

/** Split the existing test recording by attack and beat. The four demo stems sum to the
 * original samples. They exercise the same faders and processing as real separated WAVs. */
export function previewTrack(seconds: number, role: MasterTrack) {
  const wav = previewAudio(seconds);
  const samples = new Int16Array(wav, 44);
  const period = 48000 * 8;
  for (let frame = 0; frame < Math.min(samples.length / 2, period); frame++) {
    const beat = Math.floor(frame / 24000);
    const attack = Math.exp(-(frame % 24000) / 1800);
    const value = samples[frame * 2];
    const drums = Math.round(value * attack * .85);
    const bass = Math.round((value - drums) * (beat % 4 === 0 ? .8 : .12));
    const body = value - drums - bass;
    for (let side = 0; side < 2; side++) {
      const vocals = Math.round(body * (beat % 2 ? .72 : .28) + value * (side ? .08 : -.08));
      samples[frame * 2 + side] = role === "drums" ? drums : role === "bass" ? bass : role === "vocals" ? vocals : body - vocals;
    }
  }
  for (let offset = period * 2; offset < samples.length; offset += period * 2) {
    samples.copyWithin(offset, 0, period * 2);
  }
  return wav;
}

export function previewRecordings(seconds: number, tracks: boolean): Recordings {
  return { start: Math.max(0, seconds - 20), seconds: 20, loudness: -35,
    tracks: tracks ? { vocals: -44, drums: -42, bass: -40, other: -45 } : {} };
}

/** Stand-in for the native analysis of this unusually quiet, mostly midrange fixture. */
export function previewPlan(options: MasterOptions): MasterPlan {
  const { preset, style, style_amount, maximizer, loudness } = options;
  const balance: MasterPlan["balance"] = {
    balanced: [0, -.5, 1, .5], punchy: [3.5, -1.5, 2, .5], warm: [1.5, 2.5, -2, -1], clear: [0, -3, 4, 2],
  }[preset] as MasterPlan["balance"];
  const curve = options.curve ? [2, 1, -1, -1] : {
    neutral: [0, 0, 0, 0], pop: [.5, 1, 1, 1], electronic: [2, -1, .5, 1],
    rock: [1, 1, 2, 0], hip_hop: [3, -.5, 0, -.5], acoustic: [-1, 1.5, .5, 1],
  }[style ?? "electronic"];
  balance.forEach((value, i) => { balance[i] = value + curve[i] * (style_amount ?? 50) / 100; });
  const punchy = preset === "punchy";
  const presetGain = (punchy ? 5.5 : 3) + (maximizer === "off" ? 0 : 3);
  return {
    balance, width: 1.5, threshold: punchy ? -34 : -31, ratio: punchy ? 2.5 : preset === "balanced" ? 1.8 : 1.5,
    impact: { attack: punchy ? 1.5 : preset === "warm" ? -1 : 0, sustain: 0 },
    gain: { preset: presetGain, streaming: 4, apple: 2, loud: 9 }[loudness], ceiling: loudness === "loud" ? -2.2 : -1.2,
  };
}

/** One harsh range, on the vocals where they exist. */
export function previewDynamicEq(tracks: boolean): MasterDynamicEq {
  return { [tracks ? "vocals" : "song"]: [{ frequency: 2500, q: 1, threshold: -4.5, reduction: 3 }] };
}
