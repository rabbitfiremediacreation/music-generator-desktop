import { observe, type Input, type Mood, type Pose } from "./behavior";
import type { createRenderer } from "./renderer";

export interface Controls extends Input {
  mood: Mood;
  speed: number;
  busy?: boolean;
  audio: () => number;
}

export function budget(input: Input & { busy?: boolean }) {
  if (input.busy || input.activity === "generating") return 8;
  if (input.level === "still" && input.activity === "idle") return 5;
  return input.activity === "idle" ? 15 : 24;
}

/** Keep the poster on screen until the first frame and whenever motion is disabled. */
export function mount(canvas: HTMLCanvasElement, state: Controls, onCue: (cue: Pose["cue"]) => void, sample: (input: Input, dt: number) => Pose = observe) {
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  const events = new AbortController();
  const options = { signal: events.signal };
  let renderer: Awaited<ReturnType<typeof createRenderer>> | undefined;
  let frame = 0, last = 0, time = 0;
  let visible = true, paused = false;
  let loading = false;
  function tick(now: number) {
    if (!renderer) return;
    frame = requestAnimationFrame(tick);
    if (now - last < 1000 / budget(state) - 2) return;
    const dt = Math.min(.25, (now - last) / 1000);
    last = now;
    const moving = state.busy || state.activity === "generating" ? dt * .45 : dt;
    time += moving;
    state.elapsed += state.activity === "idle" ? moving * state.speed : dt;
    state.sound = Math.max(state.audio(), state.sound * Math.exp(-dt * 6));
    const pose = sample(state, moving);
    renderer.draw(pose, state.mood, time, dt);
    onCue(pose.cue);
    canvas.hidden = false;
  }
  async function sync() {
    cancelAnimationFrame(frame);
    if (document.hidden || paused || !visible || events.signal.aborted) return;
    if (reduced.matches) {
      delete canvas.dataset?.ready;
      canvas.hidden = true;
      renderer?.dispose();
      renderer = undefined;
      return;
    }
    if (loading) return;
    if (!renderer) {
      const gl = canvas.getContext("webgl2", { alpha: true, depth: false, antialias: false, powerPreference: "low-power", failIfMajorPerformanceCaveat: true });
      if (!gl || gl.isContextLost()) return;
      loading = true;
      try {
        const { createRenderer } = await import("./renderer");
        renderer = await createRenderer(canvas, gl, state.mood);
      } catch (error) {
        console.warn("Observer", error);
        return;
      } finally { loading = false; }
      if (events.signal.aborted) return renderer.dispose();
      return void sync();
    }
    last = performance.now() - 180;
    frame = requestAnimationFrame(tick);
  }
  const intersection = new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; void sync(); });
  intersection.observe(canvas.parentElement!);
  document.addEventListener("visibilitychange", sync, options);
  reduced.addEventListener("change", sync, options);
  canvas.addEventListener("webglcontextlost", event => {
    event.preventDefault();
    cancelAnimationFrame(frame);
    delete canvas.dataset?.ready;
    canvas.hidden = true;
    renderer?.dispose();
    renderer = undefined;
  }, options);
  canvas.addEventListener("webglcontextrestored", sync, options);
  function stop() {
    events.abort();
    intersection.disconnect();
    cancelAnimationFrame(frame);
    renderer?.dispose();
  }
  stop.pause = (value: boolean) => {
    if (value === paused) return;
    paused = value;
    void sync();
  };
  return stop;
}
