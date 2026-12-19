import { expect, it } from "vitest";
import { curvePoints } from "./song-curve";
import { historyRows, rowsPerSecond, SongHistory } from "./song-history";

const calm = 255 * .44;
const loud = (value: number) => new Float32Array(curvePoints).fill(value);
const after = (rows: number) => 20 + (rows + .1) / rowsPerSecond;

function rowAt(history: SongHistory, seconds: number): number[] {
  const start = history.position(seconds).historyHead * curvePoints;
  return [...history.rows.slice(start, start + curvePoints)];
}

it("freezes every row with the peaks since the row before it", () => {
  const history = new SongHistory();
  history.advance(after(0), null);
  expect(history.advance(after(.5), loud(.9))).toBe(false);
  expect(history.advance(after(1), loud(.1))).toBe(true);
  const frozen = rowAt(history, after(1));
  const quiet = new SongHistory();
  quiet.advance(after(0), null);
  quiet.advance(after(1), loud(.1));
  expect(Math.min(...frozen)).toBeGreaterThan(Math.max(...rowAt(quiet, after(1))));
  history.advance(after(2), loud(.2));
  expect(rowAt(history, after(1))).toEqual(frozen);
  expect(rowAt(history, after(2))).not.toEqual(frozen);
});

it("starts with calm waves and returns to them without music", () => {
  const history = new SongHistory();
  history.advance(after(0), loud(1));
  expect(Math.max(...history.rows)).toBeLessThan(calm);
  history.advance(after(1), loud(1));
  history.advance(after(2), null);
  expect(Math.max(...rowAt(history, after(2)))).toBeLessThan(calm);
});

it("overwrites a row only after it has crossed the whole picture", () => {
  const history = new SongHistory();
  history.advance(after(0), null);
  history.advance(after(1), loud(1));
  const frozen = rowAt(history, after(1));
  history.advance(after(historyRows), null);
  expect(rowAt(history, after(1))).toEqual(frozen);
  history.advance(after(historyRows + 1), null);
  expect(rowAt(history, after(1))).not.toEqual(frozen);
});
