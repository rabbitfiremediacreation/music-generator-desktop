import { announcePlay, onDemoPlay, type DemoPlayer } from "../demoPlayer";
import { MeterBallistics } from "./meterBallistics";
import { StemPlayer } from "./stemPlayer";

const timecode = (seconds: number) =>
  `${String(Math.floor(seconds / 60)).padStart(2, "0")}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;

/** Brings the picture of the mixer to life: play, seek and mute work, and the meters follow the sound. */
class StudioDemo extends HTMLElement implements DemoPlayer {
  #abort = new AbortController();
  #meters = new Map<string, MeterBallistics>();
  #still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  #visible = false;
  #frame = 0;
  #player!: StemPlayer;
  #seek!: HTMLInputElement;
  #clock!: HTMLElement;

  connectedCallback() {
    const { signal } = this.#abort;
    const tracks = [...this.querySelectorAll<HTMLElement>("[data-track]")];
    this.#seek = this.querySelector<HTMLInputElement>("[data-seek]")!;
    this.#clock = this.querySelector<HTMLElement>("[data-clock]")!;
    this.#player = new StemPlayer(Object.fromEntries(tracks.map(({ dataset }) => [dataset.track!, dataset.source!])), Number(this.#seek.max));

    for (const track of tracks) {
      const switches = track.querySelectorAll<HTMLButtonElement>("[data-mute]");
      for (const mute of switches) mute.addEventListener("click", () => this.#toggleMute(track.dataset.track!, switches), { signal });
    }
    for (const button of this.#playButtons) button.addEventListener("click", () => void this.#togglePlay(), { signal });
    this.#seek.addEventListener("input", () => { this.#player.seek(this.#seek.valueAsNumber); this.#draw(performance.now()); }, { signal });

    onDemoPlay(player => { if (player !== this && this.#player.playing) void this.#togglePlay(); }, signal);

    const visibility = new IntersectionObserver(([entry]) => {
      this.#visible = entry!.isIntersecting;
      this.#update();
    });
    visibility.observe(this);
    signal.addEventListener("abort", () => visibility.disconnect());
    this.toggleAttribute("data-ready", true);
  }

  disconnectedCallback() {
    cancelAnimationFrame(this.#frame);
    this.#player.pause();
    this.#abort.abort();
  }

  moment() {
    return this.#player.moment();
  }

  get #playButtons() {
    return this.querySelectorAll<HTMLButtonElement>("[data-play]");
  }

  /** A track has one switch in its waveform row and one in its channel strip, so both show the new state. */
  #toggleMute(name: string, switches: Iterable<HTMLButtonElement>) {
    this.#player.toggle(name);
    for (const button of switches) button.setAttribute("aria-pressed", String(this.#player.isMuted(name)));
    this.toggleAttribute("data-explored", true);
  }

  async #togglePlay() {
    if (this.#player.playing) this.#player.pause();
    else {
      this.dataset.state = "loading";
      announcePlay(this);
      try { await this.#player.play(); }
      catch { this.dataset.state = "error"; return; }
    }
    const { playing } = this.#player;
    this.dataset.state = playing ? "playing" : "paused";
    for (const button of this.#playButtons) button.setAttribute("aria-label", (playing ? this.dataset.pauseLabel : this.dataset.playLabel)!);
    this.#update();
  }

  /** Shows the mini player while the mixer is off screen and draws only while it is on screen. */
  #update() {
    this.querySelector<HTMLElement>(".mini-player")!.hidden = this.#visible || !this.#player.playing;
    cancelAnimationFrame(this.#frame);
    this.#frame = requestAnimationFrame(now => this.#tick(now));
  }

  #tick(now: number) {
    this.#draw(now);
    if (this.#visible && this.#player.playing) this.#frame = requestAnimationFrame(next => this.#tick(next));
  }

  #draw(now: number) {
    const { time, duration } = this.#player;
    this.style.setProperty("--progress", String(time / duration));
    this.#clock.textContent = timecode(time);
    this.#seek.value = String(time);
    this.#seek.setAttribute("aria-valuetext", timecode(time));
    if (this.#still) return;
    for (const element of this.querySelectorAll<HTMLElement>("[data-level]")) {
      const name = element.dataset.level!;
      if (!this.#meters.has(name)) this.#meters.set(name, new MeterBallistics());
      const level = this.#meters.get(name)!.next(this.#player.peak(name || undefined), now);
      element.style.setProperty("--level", this.#player.playing ? level.toFixed(3) : "0");
    }
  }
}

customElements.define("studio-demo", StudioDemo);
