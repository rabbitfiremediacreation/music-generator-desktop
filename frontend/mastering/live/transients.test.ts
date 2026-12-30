import { expect, it } from "vitest";
import { defaultMasterOptions } from "../types";
import { Channel } from "./channel";
import expected from "./transients-parity.json";
import type { LiveSettings } from "./types";

const rate = 48000, frames = 24000, period = 6000;

/** The signal of src-tauri/src/mastering/transients/parity.rs. */
function signal(frame: number) {
  const sine = (hz: number) => Math.sin(2 * Math.PI * hz * frame / rate);
  const hit = (Math.floor(frame / period) % 2 ? .1 : .5) * Math.exp(-(frame % period) / 1440);
  return new Float64Array([hit * sine(180) + .01 * sine(700), hit * sine(1900) + .01 * sine(700)]);
}

/** The song through a channel that does nothing else. */
function render(impact: LiveSettings["plan"]["impact"], width: number) {
  const channel = new Channel(rate);
  channel.configure({
    plan: { balance: [0, 0, 0, 0], ratio: 1, threshold: 0, width, gain: 0, ceiling: -1.2, impact, exciter: 0 },
    recordings: { loudness: -20, start: 0, seconds: 20, end: 20, tracks: {} },
    options: { ...defaultMasterOptions, spectral: "off", low_end: 0, tracks: false },
    original: false, matchLoudness: false,
  }, true);
  return Array.from({ length: frames + channel.delay }, (_, frame) => {
    const pair = frame < frames ? signal(frame) : new Float64Array(2);
    channel.process(pair);
    return pair;
  }).slice(channel.delay);
}

it("shapes the hits of a widened song live as in the finished master", () => {
  const sound = render(expected.impact, expected.width);
  for (const [frame, [left, right]] of Object.entries(expected.samples)) {
    expect(Math.abs(sound[Number(frame)][0] - left), frame).toBeLessThan(1e-7);
    expect(Math.abs(sound[Number(frame)][1] - right), frame).toBeLessThan(1e-7);
  }
});

it("leaves neutral hits as they are", () => {
  const sound = render({ attack: 0, sustain: 0 }, 0);
  const distance = Math.max(...sound.map(([left, right], frame) => Math.max(Math.abs(left - signal(frame)[0]), Math.abs(right - signal(frame)[1]))));
  expect(distance).toBeLessThan(1e-15);
});
