import type { CityPalette, CityScene } from "../../data/city";
import { onDemoPlay, type DemoPlayer } from "../demoPlayer";
import { City } from "./city";

/** The city behind the whole page. It travels to the look of the section in the middle of the screen. */
class CityBackdrop extends HTMLElement {
  readonly #abort = new AbortController();
  readonly #motion = matchMedia("(prefers-reduced-motion: reduce)");
  #city?: City;
  #district?: HTMLElement;
  #player?: DemoPlayer;

  connectedCallback() {
    const canvas = this.querySelector("canvas")!;
    const gl = canvas.getContext("webgl2", { alpha: false, antialias: false, depth: false, powerPreference: "low-power", failIfMajorPerformanceCaveat: true });
    if (!gl) return;
    try { this.#city = new City(canvas, gl, () => this.#player?.moment() ?? null, beat => this.#district?.style.setProperty("--beat", beat.toFixed(3))); }
    catch (error) { console.warn("CyberTek scene unavailable", error); return; }
    this.#follow(this.#city, canvas, this.#abort.signal);
  }

  disconnectedCallback() {
    this.#abort.abort();
    this.#city?.dispose();
  }

  /** Without WebGL 2 or a graphics card none of this runs, and the still picture from the stylesheet stays visible. */
  #follow(city: City, canvas: HTMLCanvasElement, signal: AbortSignal) {
    const knob = document.querySelector<HTMLInputElement>("[data-power]")!;
    const run = () => document.hidden ? city.stop() : city.run(!this.#motion.matches && knob.valueAsNumber > 0);
    const turn = () => { city.power = knob.valueAsNumber / Number(knob.max); run(); };
    const arrive = async (district: HTMLElement) => {
      this.#district?.style.removeProperty("--beat");
      this.#district = district;
      await city.show(district.dataset.scene as CityScene, district.dataset.palette as CityPalette);
      canvas.toggleAttribute("data-ready", true);
    };
    const districts = new IntersectionObserver(entries => {
      const entry = entries.find(({ isIntersecting }) => isIntersecting);
      if (entry) void arrive(entry.target as HTMLElement).catch(() => { /* The last scene stays. */ });
    }, { rootMargin: "-50% 0px -49% 0px" });
    const size = new ResizeObserver(() => city.redraw());

    for (const district of document.querySelectorAll("[data-district]")) districts.observe(district);
    size.observe(canvas);
    knob.addEventListener("input", turn, { signal });
    document.addEventListener("city-look", event => { if (event.target === this.#district) void arrive(this.#district as HTMLElement); }, { signal });
    onDemoPlay(player => { this.#player = player; }, signal);
    this.#motion.addEventListener("change", run, { signal });
    document.addEventListener("visibilitychange", run, { signal });
    canvas.addEventListener("webglcontextlost", () => { city.stop(); canvas.hidden = true; }, { signal });
    signal.addEventListener("abort", () => { districts.disconnect(); size.disconnect(); });
    turn();
  }
}

customElements.define("city-backdrop", CityBackdrop);
