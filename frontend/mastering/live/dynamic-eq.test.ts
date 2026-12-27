import { expect, it } from "vitest";
import { defaultMasterOptions, type MasterDynamicEq, type MasterTrack, type MasterTrackSettings } from "../types";
import { Channel } from "./channel";
import expected from "./dynamic-eq-parity.json";
import type { LiveSettings } from "./types";

const rate = 48000, frames = 9600;
const flat: MasterTrackSettings = {
  equalizer: { low: { frequency: 90, gain: 0 }, mid: { frequency: 400, gain: 0 }, high: { frequency: 8000, gain: 0 } },
  compressor: { ratio: 1, attack_ms: 10, release_ms: 100, threshold: 4 },
};

/** The signal of src-tauri/src/mastering/dynamic_eq/parity.rs through a channel that does nothing else. */
function render(dynamic_eq: MasterDynamicEq | undefined, role?: MasterTrack) {
  const settings: LiveSettings = {
    plan: { balance: [0, 0, 0, 0], ratio: 1, threshold: 0, width: 0, gain: 0, ceiling: -1.2, impact: { attack: 0, sustain: 0 }, exciter: 0 },
    recordings: { loudness: expected.loudness, start: 0, seconds: 20, end: 20, tracks: { vocals: expected.loudness } },
    options: { ...defaultMasterOptions, spectral: "off", low_end: 0, tracks: !!role, dynamic_eq },
    proposal: { vocals: flat }, original: false, matchLoudness: false,
  };
  const channel = new Channel(rate, role);
  channel.configure(settings, true);
  const sound = Array.from({ length: frames + channel.delay }, (_, frame) => {
    const sine = (hz: number) => Math.sin(2 * Math.PI * hz * frame / rate), loud = frame > frames / 2 ? .4 : .02;
    const pair = new Float64Array([.2 * sine(220) + loud * sine(3000), .1 * sine(220) + loud * sine(2500)]);
    channel.process(pair);
    return pair;
  });
  return sound.slice(channel.delay);
}

it.each([["song", undefined], ["vocals", "vocals"]] as const)("sounds live on %s as in the finished master", (channel, role) => {
  const sound = render({ [channel]: expected.bands }, role);
  for (const [frame, [left, right]] of Object.entries(expected.samples)) {
    expect(Math.abs(sound[Number(frame)][0] - left), frame).toBeLessThan(1e-7);
    expect(Math.abs(sound[Number(frame)][1] - right), frame).toBeLessThan(1e-7);
  }
});

it("changes nothing without a band that can act", () => {
  const untouched = render(undefined);
  const [band] = expected.bands;
  expect(render({ song: [], vocals: expected.bands })).toEqual(untouched);
  expect(render({ song: [{ ...band, reduction: 0 }] })).toEqual(untouched);
});
