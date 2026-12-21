import { announcePlay, onDemoPlay, type DemoPlayer } from "./demoPlayer";
import { StemPlayer } from "./studioDemo/stemPlayer";

const versions = ["original", "master"] as const;

/** Compares a song with its master. Both run in sync, and only the chosen one is heard. */
class MasterDemo extends HTMLElement implements DemoPlayer {
  readonly #abort = new AbortController();
  readonly #player = new StemPlayer({ original: this.dataset.original!, master: this.dataset.master! }, Number(this.dataset.seconds));
  #frame = 0;

  connectedCallback() {
    const { signal } = this.#abort;
    this.#choose("original");
    this.#button.addEventListener("click", () => void this.#toggle(), { signal });
    this.addEventListener("change", event => this.#choose((event.target as HTMLInputElement).value), { signal });
    onDemoPlay(player => { if (player !== this) this.#pause(); }, signal);
    const visibility = new IntersectionObserver(([entry]) => { if (!entry!.isIntersecting) this.#pause(); });
    visibility.observe(this);
    signal.addEventListener("abort", () => visibility.disconnect());
    this.toggleAttribute("data-ready", true);
  }

  disconnectedCallback() {
    this.#pause();
    this.#abort.abort();
  }

  moment() { return this.#player.moment(); }

  get #button() { return this.querySelector<HTMLElement>("[data-play]")!; }

  #choose(version: string) {
    this.dataset.version = version;
    for (const name of versions) if (this.#player.isMuted(name) === (name === version)) this.#player.toggle(name);
  }

  async #toggle() {
    if (this.#player.playing) { this.#pause(); return; }
    announcePlay(this);
    delete this.dataset.error;
    try { await this.#player.play(); }
    catch { this.dataset.error = ""; }
    this.#update();
  }

  #pause() {
    this.#player.pause();
    this.#update();
  }

  #update() {
    const { playing } = this.#player;
    this.toggleAttribute("data-playing", playing);
    this.#button.setAttribute("aria-label", (playing ? this.dataset.pauseLabel : this.dataset.playLabel)!);
    cancelAnimationFrame(this.#frame);
    if (playing) this.#follow();
  }

  /** Moves the playhead as long as the comparison plays. */
  #follow() {
    this.style.setProperty("--at", String(this.#player.time / this.#player.duration));
    this.#frame = requestAnimationFrame(() => this.#follow());
  }
}

customElements.define("master-demo", MasterDemo);
