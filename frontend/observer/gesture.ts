import type { AnimationAction } from "three";
import { ease } from "./behavior";

/** Blend from all contributing actions, including a gesture interrupted halfway through. */
export function gesture(actions: Map<string, AnimationAction>) {
  let current: AnimationAction | undefined;
  let progress = 1, duration = 1;
  return (target: AnimationAction, time: number, dt: number) => {
    if (current && current !== target) {
      duration = current.getClip().name === "stand-to-sit" ? 1.8 : 1.1;
      progress = 0;
    }
    current = target;
    const previous = ease(progress, 0, 1);
    progress = Math.min(1, progress + Math.min(dt, .1) / duration);
    const rate = progress === 1 ? 1 : (ease(progress, 0, 1) - previous) / (1 - previous);
    for (const action of actions.values()) {
      if (action === target) {
        if (!action.isScheduled()) {
          action.reset().setEffectiveWeight(0).play();
          action.paused = true;
          action.time = time;
        }
        const duration = action.getClip().duration;
        let delta = time - action.time;
        if (action.getClip().name === "idle-breath") delta -= Math.round(delta / duration) * duration;
        action.time = (action.time + delta * (1 - Math.exp(-dt * 6)) + duration) % duration;
        action.setEffectiveWeight(action.weight + (1 - action.weight) * rate);
      } else if (action.isScheduled()) {
        action.setEffectiveWeight(action.weight * (1 - rate));
        if (action.weight < .001) action.stop();
      }
    }
  };
}
