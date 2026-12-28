import { announcePlay, onDemoPlay } from "../../scripts/demoPlayer";
import { SongPlayer } from "../../scripts/city/songPlayer";
import { timecode } from "../../scripts/city/timecode";
import { direct } from "./director";

/** Feed the site's existing audio analyser into the same stage as the desktop preview. */
function connect(stage: HTMLElement, signal: AbortSignal) {
  function part<T extends HTMLElement>(selector: string) { return stage.querySelector<T>(selector)!; }
  const track = part<HTMLSelectElement>("select");
  const seek = part<HTMLInputElement>("input");
  const button = part<HTMLButtonElement>(".seal");
  const mini = part<HTMLElement>(".mini-player");
  const player = new SongPlayer(update, next);
  const letter = document.querySelector<HTMLDetailsElement>(".archive-letter")!;
  let selected = -1;
  let visible = true;
  direct(stage, signal);
  function update() {
    const playing = player.playing;
    const song = track.options[track.selectedIndex]!;
    button.setAttribute("aria-label", (playing ? button.dataset.pause : button.dataset.play) + " · " + song.text);
    stage.toggleAttribute("data-playing", playing);
    mini.hidden = visible || !playing;
    part("[data-mini-title]").textContent = song.text;
    if (selected !== track.selectedIndex) {
      selected = track.selectedIndex;
      const number = String(selected + 1).padStart(2, "0");
      part("[data-number]").textContent = number;
      letter.querySelector("[data-post-number]")!.textContent = number;
      letter.querySelector("[data-post-title]")!.textContent = song.text;
      letter.querySelectorAll<HTMLElement>(".idea").forEach((item, index) => { item.hidden = index !== selected; });
    }
    seek.max = song.dataset.seconds!;
    seek.value = String(player.time);
    seek.setAttribute("aria-valuetext", timecode(player.time));
    part("[data-time]").textContent = timecode(player.time);
    part("[data-duration]").textContent = timecode(+seek.max);
  }
  async function play() {
    const error = part(".archive-error");
    error.hidden = true;
    announcePlay(player);
    try {
      await player.play(track.value);
      seek.disabled = false;
    } catch (reason) {
      if (!(reason instanceof DOMException && reason.name === "AbortError")) error.hidden = false;
    }
    update();
  }
  function next() {
    track.selectedIndex = (track.selectedIndex + 1) % track.length;
    void play();
  }
  track.addEventListener("change", play, { signal });
  button.addEventListener("click", () => player.playing ? player.pause() : void play(), { signal });
  part("[data-mini-play]").addEventListener("click", () => player.pause(), { signal });
  seek.addEventListener("input", () => player.seek(seek.valueAsNumber), { signal });
  onDemoPlay(other => { if (other !== player) player.pause(); }, signal);
  const visibility = new IntersectionObserver(([entry]) => { visible = entry!.isIntersecting; update(); });
  visibility.observe(part(".listening"));
  signal.addEventListener("abort", () => { player.pause(); visibility.disconnect(); });
  update();
}

class ArchiveStage extends HTMLElement {
  private session?: AbortController;
  connectedCallback() {
    this.session = new AbortController();
    connect(this, this.session.signal);
  }
  disconnectedCallback() { this.session?.abort(); }
}
customElements.define("archive-stage", ArchiveStage);
