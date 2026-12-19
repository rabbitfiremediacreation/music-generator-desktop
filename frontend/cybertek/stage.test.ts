import { expect, it, vi } from "vitest";
import { Stage } from "./stage";

it("shows the first item and then hands over to the next one in the other slot", async () => {
  const place = vi.fn();
  const stage = new Stage<string>(async (item, slot) => () => place(item, slot));
  await stage.show("dj");
  expect(stage).toMatchObject({ current: "dj", previous: undefined, slot: 1 });
  expect([stage.progress(10, false), stage.progress(20, false)]).toEqual([0, 1]);
  await stage.show("singer");
  expect(place.mock.calls).toEqual([["dj", 1], ["singer", 0]]);
  expect(stage).toMatchObject({ current: "singer", previous: "dj", slot: 0 });
  expect(stage.progress(20, false)).toBe(0);
});

it("shows the result at once while the picture stands still", async () => {
  const stage = new Stage<string>(async () => undefined);
  await stage.show("samurai");
  expect([stage.progress(12, true), stage.progress(12, false)]).toEqual([1, 1]);
});

it("ignores a picture that arrives after a later choice", async () => {
  const place = vi.fn();
  let finishSlow!: (place: () => void) => void;
  const slow = new Promise<() => void>(resolve => { finishSlow = resolve; });
  const stage = new Stage<string>(async item => item === "dj" ? slow : () => place(item));
  const outdated = stage.show("dj");
  await stage.show("bassist");
  finishSlow(() => place("dj"));
  await outdated;
  expect(place.mock.calls).toEqual([["bassist"]]);
});
