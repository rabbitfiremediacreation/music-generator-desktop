import { AnimationClip, AnimationMixer, Group } from "three";
import { expect, it } from "vitest";
import { gesture } from "./gesture";

it("blends a reversal from the visible pose without dropping a contributing clip", () => {
  const mixer = new AnimationMixer(new Group());
  const actions = ["stand-to-sit", "write", "wall"].map(name => mixer.clipAction(new AnimationClip(name, 4, [])));
  const blend = gesture(new Map(actions.map(action => [action.getClip().name, action])));
  const [sit, write, wall] = actions;
  function step(target: typeof sit) {
    blend(target, 1, 1 / 15);
    mixer.update(1 / 15);
    const total = actions.reduce((sum, action) => sum + (action.isScheduled() ? action.weight : 0), 0);
    expect(total).toBeCloseTo(1, 2);
  }
  step(sit);
  for (let i = 0; i < 13; i++) step(write);
  expect(sit.weight).toBeGreaterThan(.5);
  const remaining = sit.weight;
  step(wall);
  expect(sit.weight).toBeCloseTo(remaining, 1);
  expect(write.weight).toBeGreaterThan(.4);
  for (let i = 0; i < 18; i++) step(sit);
  expect(sit.weight).toBe(1);
  expect(wall.isScheduled()).toBe(false);
  expect(write.isScheduled()).toBe(false);
});
