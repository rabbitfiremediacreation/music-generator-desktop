import { ease, type Mood } from "./behavior";

/** Drive both the WebGL mix and the surrounding surface with the same sample. */
export function daylight(surface: HTMLElement | null) {
  let phase: number | undefined;
  function sample(mood: Mood, dt: number) {
    const target = Number(mood === "morning");
    if (phase === target) return target;
    phase ??= target;
    phase += Math.sign(target - phase) * Math.min(Math.abs(target - phase), dt / 1.2);
    const sun = ease(phase, 0, 1);
    surface?.style.setProperty("--observer-sun", `${sun * 100}%`);
    if (surface?.classList.contains("city-page")) surface.dataset.sky = sun > .45 ? "day" : "night";
    return sun;
  }
  sample.dispose = () => {
    if (!surface) return;
    surface.style.removeProperty("--observer-sun");
    delete surface.dataset.sky;
  };
  return sample;
}
