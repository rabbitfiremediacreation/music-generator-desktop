import { ease, observe, type Input, type Pose } from "../../../../../frontend/observer/behavior";

/** Choreograph each chapter using the same rig and clock as the desktop. */
export function chapter(id: string, input: Input, opened = false): Pose {
  const { elapsed, sound, pointer } = input;
  const pose = (activity: Input["activity"], age = elapsed) => observe({ ...input, activity, elapsed: age });
  switch (id) {
    case "create":
      return observe({ ...input, activity: "generating", progress: ease(elapsed, 0, 3.8) });
    case "mix":
      return { ...pose("writing"), tension: .45 + sound * .55, pulse: sound, light: .2 + sound * .8, aperture: sound * .75 };
    case "master":
      return { ...pose("playing"), tension: .75 + sound * .25, gazeY: -.12 };
    case "remix":
      return { ...pose("done", Math.max(1.3, 5.8 - elapsed)), x: -.09 };
    case "themes":
      return { ...pose("idle", 11), yaw: 2.1 + ease(elapsed, .2, 3) * .85 };
    case "mcp":
      return { ...pose("done", Math.min(3.2, elapsed)), file: 0, letter: 0, distance: 2.6, yaw: 3.75, x: .14,
        gazeX: pointer[0] * .32, gazeY: pointer[1] * .2 };
    case "engines":
      return { ...pose("idle", 11), clip: "wake", time: Math.min(elapsed, 3.78), distance: 2, yaw: 3.42 };
    case "offline":
      return { ...pose("away"), distance: 4.25, x: .31 };
    case "book":
      return { ...pose("idle", 3), clip: "write", time: 1.6 + Math.sin(elapsed * 1.8) * .28, yaw: 2.12, x: -.04 };
    case "download":
      if (!opened) return { ...pose("glass"), distance: 1.32 };
      return { ...pose("glass", Math.max(0, 3.5 - elapsed)), distance: 1.65, yaw: 3.48,
        aperture: .72 * ease(elapsed, .5, 2.5), light: .2 + .75 * ease(elapsed, .5, 2.5), gazeY: .21 };
    default:
      return { ...pose("idle", 3 + .3 * Math.sin(elapsed)), pulse: sound,
        aperture: .19 + sound * .56, light: .2 + sound * .75 };
  }
}
