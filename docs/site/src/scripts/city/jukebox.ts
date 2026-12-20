import { announcePlay, onDemoPlay, type DemoPlayer } from "../demoPlayer";
import { SongPlayer } from "./songPlayer";
import { timecode } from "./timecode";

/** The hero: plays the songs of the jukebox one after the other and dresses the city for them. */
class CityStage extends HTMLElement implements DemoPlayer {
  readonly #abort = new AbortController();
  readonly #player = new SongPlayer(() => this.#update(), () => void this.#play(this.#next));
  #visible = true;

  connectedCallback() {
    const { signal } = this.#abort;
    this.addEventListener("change", event => { if ((event.target as HTMLInputElement).type === "radio") this.#showLook(); }, { signal });
    if (this.#songs.length) this.#connectJukebox(signal);
    this.toggleAttribute("data-ready", true);
  }

  disconnectedCallback() {
    this.#player.pause();
    this.#abort.abort();
  }

  moment() { return this.#player.moment(); }

  get #songs() { return [...this.querySelectorAll<HTMLElement>("[data-song]")]; }
  get #song() { return this.#part("[data-song][aria-current]"); }
  get #next() { return this.#songs[(this.#songs.indexOf(this.#song) + 1) % this.#songs.length]!; }
  get #seek() { return this.#part<HTMLInputElement>("[data-seek]"); }

  #part<T extends HTMLElement>(selector: string) { return this.querySelector<T>(selector)!; }

  #connectJukebox(signal: AbortSignal) {
    for (const song of this.#songs) song.addEventListener("click", () => void this.#play(song), { signal });
    this.#part("[data-play]").addEventListener("click", () => this.#player.playing ? this.#player.pause() : void this.#play(this.#song), { signal });
    this.#part("[data-mini-play]").addEventListener("click", () => this.#player.pause(), { signal });
    this.#seek.addEventListener("input", () => this.#player.seek(this.#seek.valueAsNumber), { signal });
    onDemoPlay(player => { if (player !== this) this.#player.pause(); }, signal);
    const visibility = new IntersectionObserver(([entry]) => { this.#visible = entry!.isIntersecting; this.#update(); });
    visibility.observe(this);
    signal.addEventListener("abort", () => visibility.disconnect());
  }

  #showLook() {
    const chosen = (name: string) => this.#part<HTMLInputElement>(`[name="${name}"]:checked`).value;
    Object.assign(this.dataset, { scene: chosen("city-scene"), palette: chosen("city-colors") });
    this.dispatchEvent(new CustomEvent("city-look", { bubbles: true }));
  }

  /** A song brings its own scene, colors and character along. */
  #dress({ scene, palette, character }: DOMStringMap) {
    this.dataset.character = character;
    for (const [name, value] of [["city-scene", scene], ["city-colors", palette]])
      this.#part<HTMLInputElement>(`[name="${name}"][value="${value}"]`).checked = true;
    this.#showLook();
  }

  /** Puts a song on the deck. */
  #load(song: HTMLElement) {
    this.#song.removeAttribute("aria-current");
    song.setAttribute("aria-current", "true");
    this.#part("[data-title]").textContent = song.dataset.song!;
    this.#part("[data-length]").textContent = timecode(Number(song.dataset.seconds));
    this.#seek.max = song.dataset.seconds!;
    this.#seek.disabled = false;
    this.#dress(song.dataset);
  }

  async #play(song: HTMLElement) {
    if (song !== this.#song || this.#seek.disabled) this.#load(song);
    announcePlay(this);
    delete this.dataset.error;
    try {
      const started = this.#player.play(song.dataset.source!);
      this.#update();
      await started;
    }
    catch (error) { if ((error as Error).name !== "AbortError") this.dataset.error = ""; }
    this.#update();
  }

  #update() {
    const { playing } = this.#player;
    const title = this.#song.dataset.song!;
    const play = this.#part("[data-play]");
    const mini = this.#part(".mini-player");
    this.toggleAttribute("data-playing", playing);
    play.setAttribute("aria-label", `${playing ? play.dataset.pauseLabel : play.dataset.playLabel}: ${title}`);
    mini.hidden = this.#visible || !playing;
    mini.querySelector("[data-mini-title]")!.textContent = title;
    this.#showTime(this.#player.time);
  }

  #showTime(time: number) {
    const seek = this.#seek;
    seek.value = String(time);
    seek.style.setProperty("--progress", String(Math.min(time / Number(seek.max), 1)));
    seek.setAttribute("aria-valuetext", timecode(time));
    this.#part("[data-clock]").textContent = timecode(time);
  }
}

customElements.define("city-stage", CityStage);
