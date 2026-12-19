import type { CyberMotion } from "./settings";

/** Scene seconds per real second, and drawn frames per second. */
const pace: Record<Exclude<CyberMotion, "off">, { speed: number; fps: number }> = {
  calm: { speed: .4, fps: 20 },
  full: { speed: 1, fps: 30 },
};
// Timestamps jitter around the display interval; without tolerance a 30 Hz target drops to 20 Hz on a 60 Hz display.
const toleranceMs = 3;
const longestStepSeconds = .25;

/** Calls back with the scene time at a limited frame rate. The time continues where it stopped. */
export class SceneClock {
  readonly #draw: (seconds: number, elapsed: number) => void;
  // Start inside the scene, so that a still picture already shows drops, traffic and the drone.
  #seconds = 12;
  #frame = 0;

  constructor(draw: (seconds: number, elapsed: number) => void) {
    this.#draw = draw;
  }

  run(motion: CyberMotion): void {
    this.stop();
    if (motion === "off") { this.redraw(); return; }
    const { speed, fps } = pace[motion];
    let last = performance.now();
    const tick = (now: number) => {
      this.#frame = requestAnimationFrame(tick);
      if (now - last < 1000 / fps - toleranceMs) return;
      const elapsed = Math.min(longestStepSeconds, (now - last) / 1000);
      last = now;
      this.#seconds += elapsed * speed;
      this.#draw(this.#seconds, elapsed);
    };
    this.#frame = requestAnimationFrame(tick);
  }

  /** Draw the current moment again, for example after a resize. */
  redraw(): void {
    this.#draw(this.#seconds, 0);
  }

  stop(): void {
    cancelAnimationFrame(this.#frame);
  }
}
