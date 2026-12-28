import { useEffect, useRef, useSyncExternalStore } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { onTrashMove } from "../../backend";
import { subscribeTheme } from "../../desktop-theme";
import { activity } from "../../observer/activity";
import { artwork } from "../../observer/assets";
import { observe } from "../../observer/behavior";
import { movement } from "../../observer/movement";
import { currentObserver } from "../../observer/settings";
import { mount, type Controls } from "../../observer/stage";
import { usePlayer } from "../player";
import { followJobs } from "./jobs";

export default function ObserverCanvas() {
  const { mood, motion } = useSyncExternalStore(subscribeTheme, currentObserver);
  const { engine, playing } = usePlayer();
  const client = useQueryClient();
  const canvas = useRef<HTMLCanvasElement>(null);
  const actor = useRef<ReturnType<typeof activity>>(null);
  const state = useRef<Controls>(null);

  useEffect(() => {
    const element = canvas.current!;
    if (motion === "still" || !artwork("observer.glb")) return;
    const controls: Controls = {
      activity: "idle", level: "alive", mood: currentObserver().mood, seed: Math.floor(Math.random() * 2 ** 32),
      elapsed: 0, speed: 1, progress: 0, pointer: [0, 0], sound: 0,
      audio() {
        if (controls.activity !== "playing") return 0;
        const audio = engine.current?.getDecodedData();
        if (!audio) return 0;
        const samples = audio.getChannelData(0);
        const start = Math.floor((engine.current?.getCurrentTime() ?? 0) * audio.sampleRate);
        let peak = 0;
        for (let i = start; i < Math.min(start + 1024, samples.length); i++) peak = Math.max(peak, Math.abs(samples[i]));
        return Math.min(1, peak * 16);
      },
    };
    state.current = controls;
    const driver = activity(controls);
    actor.current = driver;
    const events = new AbortController();
    const options = { signal: events.signal };
    const stopLetters = onTrashMove(driver.moveLetter);
    const stopJobs = followJobs(client, driver, active => { controls.busy = active; });
    const move = movement();
    const stop = mount(element, controls, () => {}, (input, dt) => {
      const pose = observe(input);
      if (input.activity === "error") Object.assign(pose, { clip: "reset", time: Math.min(input.elapsed, 4.49), power: 1 });
      return move(pose, dt);
    });
    function minimized() {
      if (!("__TAURI_INTERNALS__" in window)) return;
      void getCurrentWindow().isMinimized().then(value => {
        if (!events.signal.aborted) stop.pause(value);
      }).catch(() => {});
    }
    window.addEventListener("resize", minimized, options);
    window.addEventListener("blur", minimized, options);
    window.addEventListener("focus", minimized, options);
    document.addEventListener("input", event => {
      if (event.target instanceof HTMLElement && event.target.matches(".generation-card :is(textarea,input[type=text],input:not([type])), .easy-form textarea")) driver.writing();
    }, options);
    window.addEventListener("pointermove", e => {
      controls.pointer = [e.clientX / innerWidth * 2 - 1, e.clientY / innerHeight * 2 - 1];
    }, options);
    return () => {
      events.abort();
      stopJobs();
      stopLetters();
      driver.stop();
      stop();
      delete element.dataset.ready;
      element.hidden = true;
      actor.current = null;
      state.current = null;
    };
  }, [client, engine, motion]);

  useEffect(() => { actor.current?.playback(playing); }, [playing, motion]);
  useEffect(() => { if (state.current) state.current.mood = mood; }, [mood]);

  const poster = artwork(mood + "-still.webp");
  const flowers = artwork("banks.webp");
  return <div className="observer-scene" aria-hidden="true" style={poster ? { backgroundImage: `url("${poster}")` } : undefined}>
    <canvas hidden ref={canvas} onAnimationEnd={event => { event.currentTarget.dataset.ready = ""; }} />
    {flowers && <div className="observer-banks" style={{ backgroundImage: `url("${flowers}")` }} />}
  </div>;
}
