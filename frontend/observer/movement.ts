import { ease, type Pose } from "./behavior";

/** Continue from the last rendered pose after an interruption. */
export function movement(fixed = false) {
  let last: Pose | undefined;
  return (pose: Pose, dt: number): Pose => {
    const next = fixed ? { ...pose, distance: 2.98, focusY: .49 } : { ...pose };
    next.light = Math.max(.18, next.light);
    next.aperture = Math.max(.16, next.aperture);
    if (last) {
      const rate = 1 - Math.exp(-Math.min(.1, dt) * 3);
      for (const key of ["x", "gazeX", "gazeY", "aperture", "light", "tension", "letter", "file", "pulse", "sink", "power"] as const) {
        next[key] = last[key] + (next[key] - last[key]) * rate;
      }
      const turn = next.yaw - last.yaw;
      next.yaw = last.yaw + Math.atan2(Math.sin(turn), Math.cos(turn)) * rate;
    }
    last = next;
    return { ...next, letter: ease(next.letter, .01, .99) };
  };
}
