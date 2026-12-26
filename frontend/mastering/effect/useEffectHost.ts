import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { effectApi, effectsQuery } from "./api";
import type { EffectList, WindowChange } from "./types";

/** Every job gets its own, ever growing number, for the same reasons as a preview, see `MasterPreview`. */
let requests = Date.now();

export type HostPhase = "searching" | "checking" | "loading" | "open" | "rendering";
/** Opens a window and answers with its last settings. */
type OpenWindow = (request: number, onChange: (change: WindowChange) => void) => Promise<string | null>;

/**
 * Runs one job with foreign plug-ins at a time: a search, another look at one bundle, an open window or a track that
 * goes through an effect. Leaving the dialog ends it. `inWindow` is true from the click on a window until it has closed.
 * `open` tells whether the window was there and has closed without a failure.
 */
export function useEffectHost() {
  const client = useQueryClient(), running = useRef<number>(null), stopped = useRef(false), left = useRef(false);
  const [phase, setPhase] = useState<HostPhase | null>(null), [silent, setSilent] = useState(false);
  const [percent, setPercent] = useState(0), [error, setError] = useState<unknown>(null);

  async function run(phase: HostPhase, job: (request: number) => Promise<void>) {
    if (running.current !== null || left.current) return false;
    const request = running.current = ++requests;
    stopped.current = false;
    setPhase(phase);
    setError(null);
    setSilent(false);
    setPercent(0);
    try {
      await job(request);
      return true;
    } catch (cause) {
      if (!stopped.current) setError(cause);
      return false;
    } finally {
      running.current = null;
      setPhase(null);
    }
  }
  const list = (effects: EffectList) => client.setQueryData(effectsQuery().queryKey, effects);
  const search = () => run("searching", async request => { list(await effectApi.search(request)); });
  const check = (bundle: string) => run("checking", async request => { list(await effectApi.check(bundle, request)); });
  async function open(show: OpenWindow, onSettings: (state: string) => void) {
    let opened = false;
    const closed = await run("loading", async request => {
      const last = await show(request, change => {
        if (change === "opened") { opened = true; setPhase("open"); }
        else if (change === "silent") setSilent(true);
        else onSettings(change.settings);
      });
      if (last) onSettings(last);
    });
    return opened && closed;
  }
  const render = (job: (request: number, onProgress: (percent: number) => void) => Promise<void>) =>
    run("rendering", request => job(request, setPercent));
  function stop() {
    if (running.current === null) return;
    stopped.current = true;
    void effectApi.stop(running.current).catch(() => {});
  }
  useEffect(() => {
    left.current = false;
    return () => { left.current = true; stop(); };
  }, []);
  return { phase, silent, percent, error, inWindow: phase === "loading" || phase === "open", search, check, open, render, stop };
}
