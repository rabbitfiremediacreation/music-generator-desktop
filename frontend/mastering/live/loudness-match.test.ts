import { expect, it } from "vitest";
import { LoudnessMatch } from "./loudness-match";
import { BusMeter } from "./meter";

const rate = 44100;

it("matches perceived level across different spectra and follows a moving insert without boosting quiet audio", () => {
  const match = new LoudnessMatch(rate);
  const a = new Float64Array(2), b = new Float64Array(2);
  const dry = new BusMeter(rate), wet = new BusMeter(rate);
  const play = (gain: number) => {
    for (let frame = 0; frame < 4 * rate; frame++) {
      const phase = 2 * Math.PI * frame / rate;
      a.fill(.1 * Math.sin(200 * phase));
      b.fill(gain * .1 * Math.sin(4000 * phase));
      match.process(a, b);
      dry.add(a[0], a[1]);
      wet.add(b[0], b[1]);
    }
    return { original: dry.read(), master: wet.read() };
  };
  match.configure(false, 0, true);
  const direct = play(1);
  expect(direct.master.loudness - direct.original.loudness).toBeGreaterThan(3);
  match.configure(true, 0, false);
  const bright = play(1);
  expect(bright.master.loudness).toBeCloseTo(bright.original.loudness, 2);
  expect(bright.original.loudness).toBeCloseTo(direct.original.loudness, 2);
  const reduced = play(.25);
  expect(reduced.original.loudness).toBeCloseTo(reduced.master.loudness, 2);
  expect(reduced.master.loudness).toBeCloseTo(direct.master.loudness - 20 * Math.log10(4), 2);
  const muted = play(0);
  expect(muted.master.left).toBe(0);
  expect(muted.original.loudness).toBeCloseTo(reduced.original.loudness, 2);
});
