export const activities = ["idle", "writing", "generating", "done", "playing", "error", "cancel", "trash", "restore", "away", "back", "glass"] as const;
export type Activity = typeof activities[number];
export type Level = "still" | "alive" | "eerie";
export type Mood = "rain" | "morning";
export interface Input {
  activity: Activity;
  level: Level;
  elapsed: number;
  progress: number;
  sound: number;
  seed: number;
  idleRun?: number;
  pointer: [number, number];
}

export const unit = (n: number) => Math.min(1, Math.max(0, n));
export function ease(t: number, start: number, end: number) {
  const x = unit((t - start) / (end - start));
  return x * x * (3 - 2 * x);
}

/** Sample independently of the display refresh rate or missed frames. */
function choice(seed: number, period: number) {
  let bits = seed + Math.imul(period + 1, 0x9e3779b9);
  bits = Math.imul(bits ^ (bits >>> 16), 0x21f0aaad);
  bits = Math.imul(bits ^ (bits >>> 15), 0x735a2d97);
  return ((bits ^ (bits >>> 15)) >>> 0) / 4294967296;
}

function idle({ elapsed, level, seed, idleRun = 0 }: Input) {
  if (level === "still") return "breathe";
  const cycle = Math.floor(elapsed / 42);
  const local = elapsed % 42;
  if (cycle === 0 && local < 10) return "read";
  if (local < 14 || local > 30) return "breathe";
  const interval = level === "alive" ? 21 : 4;
  const period = Math.round(cycle / interval);
  const visit = period + idleRun;
  const jitter = level === "alive" ? Math.floor(choice(seed + 1, visit) * 7) - 3 : 0;
  if (period > 0 && cycle === period * interval + jitter) {
    return choice(seed + 2, visit) < .24 ? "glass" : "stare";
  }
  const roll = choice(seed + idleRun, cycle);
  if (roll < .24) return "walk";
  if (roll < .52) return "read";
  if (roll < .67) return "write";
  return "glance";
}

/** Translate a library event into an actor cue. Distances are in metres from the glass. */
export function observe(input: Input) {
  const { activity, level, elapsed: t, pointer } = input;
  const cue = activity === "idle" ? idle(input) : activity;
  const age = activity === "idle" && t >= 10 ? t % 42 - 14 : t;
  const pulse = cue === "playing" ? unit(input.sound) : 0;
  const progress = unit(input.progress);
  const breath = (t * (level === "still" ? .32 : 1)) % 9.6;
  const pose = {
    cue, clip: "idle-breath", time: breath, distance: 4.65, yaw: .18, x: 0,
    gazeX: 0, gazeY: 0, aperture: 0, pulse, light: .07, tension: 0, letter: 0,
    sink: 0, file: 0, power: 1,
  };
  function gesture(clip: string, time: number, distance: number, yaw = Math.PI) {
    Object.assign(pose, { clip, time, distance, yaw });
  }
  switch (cue) {
    case "read":
    case "write":
      gesture(cue, Math.min(cue === "read" ? 2.35 : 1.8, age * .68) + .13 * Math.sin(age * 1.6), 2.98, 2.13);
      pose.x = -.07;
      pose.letter = ease(age, .9, 2.3);
      break;
    case "glance":
      gesture("listen", 1.4, 3.2);
      pose.gazeX = pointer[0] * .36;
      pose.gazeY = pointer[1] * .19;
      break;
    case "walk": {
      const outbound = ease(age, 1.8, 5.2);
      const inbound = ease(age, 9.2, 12.6);
      const stride = outbound + inbound;
      pose.x = (outbound - inbound) * 1.053;
      pose.yaw = Math.PI * (.5 * ease(age, 0, 1.6) - ease(age, 6, 8.7) + .5 * ease(age, 13, 16));
      if (stride % 1) gesture("walk", stride % 1 * .933, 4.65, pose.yaw);
      break;
    }
    case "stare":
    case "glass": {
      const idleVisit = activity === "idle";
      const approach = idleVisit ? ease(age, 0, 9) * (1 - ease(age, 13, 16)) : 1;
      const hand = ease(age, idleVisit ? 7 : 0, idleVisit ? 11 : 3.5);
      gesture(cue === "glass" ? "wall" : "idle-breath", cue === "glass" ? 2.1 * hand : breath, 4.65 - 3.71 * approach);
      break;
    }
    case "writing":
      gesture("listen", Math.min(1.48, t * .85), 2.4, 2.84);
      break;
    case "generating":
      gesture("heart", 1.45 + .38 * progress, 1.52, 3.03);
      pose.aperture = .12 + .88 * progress;
      pose.light = .1 + .9 * progress;
      pose.tension = .32 + .68 * progress;
      break;
    case "playing":
      gesture("idle-breath", breath, 1.78, 3.02);
      pose.aperture = .56 + pulse * .32;
      pose.light = .22 + pulse * .78;
      break;
    case "done":
      gesture("reach", Math.min(3.38, t * .54), 3.55, 2);
      pose.letter = ease(t, .2, 1);
      pose.x = -.3;
      pose.file = ease(t, 2, 4.9);
      break;
    case "trash":
    case "restore":
      gesture("read", 2.1, 3.37, 2.42);
      pose.sink = cue === "trash" ? ease(t, 1, 4.5) : 1 - ease(t, .3, 3.8);
      pose.letter = 1 - ease(pose.sink, .92, 1);
      break;
    case "error":
      gesture(t < 1.8 ? "flicker" : "reset", t < 1.8 ? t : Math.min(4.49, t - 1.8), 2.35);
      pose.power = t < 1.8 ? .55 + .3 * Math.cos(t * 15) : .24 + .76 * ease(t, 2, 5);
      break;
    case "cancel":
      gesture("heart", 1.85 * (1 - ease(t, 0, 2.4)), 2.54);
      pose.aperture = .65 * (1 - ease(t, 0, 1.6));
      break;
    case "away":
      gesture("stand-to-sit", Math.min(t, 3.83), 3.6, 2.1);
      break;
    case "back":
      if (t < 3.83) gesture("sit-to-stand", t, 3.6, 2.1);
      else gesture("wake", Math.min(t - 3.83, 3.78), 1.82);
      break;
  }
  return pose;
}

export type Pose = ReturnType<typeof observe> & { focusY?: number };
