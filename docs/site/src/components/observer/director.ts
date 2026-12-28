import { onDemoPlay, type DemoPlayer } from "../../scripts/demoPlayer";
import { mount, type Controls } from "../../../../../frontend/observer/stage";
import { chapter } from "./chapter";
import { movement } from "../../../../../frontend/observer/movement";
import { chapterIndex, settle } from "./position";

/** Follow the chapter in the middle of the viewport, including deep links. */
export function direct(stage: HTMLElement, signal: AbortSignal) {
  const letter = document.querySelector<HTMLDetailsElement>(".archive-letter")!;
  const canvas = stage.querySelector("canvas")!;
  const sections = [...document.querySelectorAll<HTMLElement>("[data-feature]")];
  const options = { signal };
  let source: DemoPlayer | undefined;
  let section = "", started = 0;
  const state: Controls = {
    activity: "idle", level: "alive", mood: "morning", seed: 2026, elapsed: 0, speed: 1,
    progress: 0, sound: 0, pointer: [0, 0],
    audio() {
      const samples = source?.moment()?.audio.getChannelData(0);
      if (!samples) return 0;
      let energy = 0;
      for (const sample of samples) energy += sample * sample;
      return Math.min(1, Math.sqrt(energy / samples.length) * 3);
    },
  };
  onDemoPlay(player => { source = player; }, signal);
  const weather = stage.querySelectorAll<HTMLButtonElement>("[data-weather]");
  function change(mood: string) {
    if (mood !== "morning" && mood !== "rain") return;
    stage.dataset.mood = state.mood = mood;
    for (const item of weather) item.setAttribute("aria-pressed", String(item.dataset.weather === mood));
    document.querySelector<HTMLInputElement>(`[name=studio-theme][value="${mood}"]`)!.checked = true;
  }
  for (const item of weather) item.addEventListener("click", () => change(item.dataset.weather!), options);
  for (const radio of document.querySelectorAll<HTMLInputElement>("[name=studio-theme]")) {
    radio.addEventListener("change", () => change(radio.value), options);
  }
  letter.addEventListener("toggle", () => {
    if (section === "download") started = state.elapsed;
    if (letter.open && letter.getBoundingClientRect().bottom > innerHeight) {
      letter.scrollIntoView({ block: "nearest" });
    }
  }, options);
  const move = movement(true);
  let selected = -1;
  const position = settle(index => {
    const id = sections[index]?.id ?? "";
    if (id === section) return;
    stage.dataset.chapter = section = id;
    started = state.elapsed;
  });
  signal.addEventListener("abort", position.stop);
  function locate(immediate = false) {
    const tops = sections.map(item => item.getBoundingClientRect().top);
    const line = innerHeight * (innerWidth <= 736 ? .62 : .5);
    selected = chapterIndex(tops, selected, line, immediate ? 0 : innerHeight * .07);
    if (immediate) position.show(selected);
    else position.scroll(selected);
  }
  window.addEventListener("scroll", () => locate(), { ...options, passive: true });
  window.addEventListener("resize", () => locate(true), options);
  window.addEventListener("pointermove", e => {
    state.pointer = [e.clientX / innerWidth * 2 - 1, e.clientY / innerHeight * 2 - 1];
  }, options);
  locate(true);
  function start() {
    const memory = (navigator as Navigator & { deviceMemory?: number }).deviceMemory;
    if (signal.aborted || (memory && memory <= 4) || navigator.hardwareConcurrency <= 4) return;
    const stop = mount(canvas, state, () => {}, (input, dt) => {
      const local = { ...input, elapsed: input.elapsed - started };
      return move(chapter(section, local, letter.open), dt);
    });
    signal.addEventListener("abort", stop);
  }
  function ready() {
    locate();
    if (window.requestIdleCallback) window.requestIdleCallback(start, { timeout: 1250 });
    else setTimeout(start, 100);
  }
  if (document.readyState === "complete") ready();
  else window.addEventListener("load", ready, { signal, once: true });
}
