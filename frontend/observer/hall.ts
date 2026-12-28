import type { Texture } from "three";
import type { Mood } from "./behavior";
import { daylight } from "./daylight";

/** Keep one exposure resident. Start blending only once the other texture is ready. */
export async function hall(initial: Mood, surface: HTMLElement | null, load: (mood: Mood) => Promise<Texture>) {
  const images: Partial<Record<Mood, Texture>> = { [initial]: await load(initial) };
  const light = daylight(surface);
  let loading = false, disposed = false;
  let failed: Mood | undefined;

  async function prepare(mood: Mood) {
    loading = true;
    try {
      const image = await load(mood);
      if (disposed) image.dispose();
      else images[mood] = image;
    } catch (error) {
      failed = mood;
      console.warn("Observer", error);
    } finally { loading = false; }
  }

  function release(mood: Mood) {
    images[mood]?.dispose();
    delete images[mood];
  }

  function sample(mood: Mood, dt: number) {
    const other = mood === "rain" ? "morning" : "rain";
    if (failed === other) failed = undefined;
    if (!images[mood] && !loading && failed !== mood) void prepare(mood);
    const sun = light(images[mood] ? mood : other, dt);
    if (images[other] && sun === Number(mood === "morning")) release(other);
    return { sun, rain: images.rain ?? images.morning!, morning: images.morning ?? images.rain! };
  }

  function dispose() {
    disposed = true;
    light.dispose();
    release("rain");
    release("morning");
  }
  return { sample, dispose };
}
