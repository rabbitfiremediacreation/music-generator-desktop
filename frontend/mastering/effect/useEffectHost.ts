import { useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import type { MasterOptions } from "../types";
import { effectApi, effectsQuery } from "./api";
import type { EffectList, MasterEffect } from "./types";

/** Every job gets its own, ever growing number, for the same reasons as a preview, see `MasterPreview`. */
let requests = Date.now();

export type HostPhase = "searching" | "checking" | "loading" | "open";

/**
 * Runs one job with foreign plug-ins at a time: a search, another look at one bundle or an open window. Leaving the
 * dialog ends it. `inWindow` is true from the click on a window until it has closed.
 */
export function useEffectHost() {
  const client = useQueryClient(), running = useRef<number>(null), stopped = useRef(false);
  const [phase, setPhase] = useState<HostPhase | null>(null), [silent, setSilent] = useState(false), [error, setError] = useState<unknown>(null);

  async function run(phase: HostPhase, job: (request: number) => Promise<void>) {
    if (running.current !== null) return;
    const request = running.current = ++requests;
    stopped.current = false;
    setPhase(phase);
    setError(null);
    setSilent(false);
    try { await job(request); }
    catch (cause) { if (!stopped.current) setError(cause); }
    running.current = null;
    setPhase(null);
  }
  const list = (effects: EffectList) => client.setQueryData(effectsQuery().queryKey, effects);
  const search = () => run("searching", async request => { list(await effectApi.search(request)); });
  const check = (bundle: string) => run("checking", async request => { list(await effectApi.check(bundle, request)); });
  const open = (song: string, options: MasterOptions, effect: MasterEffect, onSettings: (state: string) => void) => run("loading", async request => {
    const last = await effectApi.open(song, options, effect, request, change => {
      if (change === "opened") setPhase("open");
      else if (change === "silent") setSilent(true);
      else onSettings(change.settings);
    });
    if (last) onSettings(last);
  });
  function stop() {
    if (running.current === null) return;
    stopped.current = true;
    void effectApi.stop(running.current).catch(() => {});
  }
  useEffect(() => stop, []);
  return { phase, silent, error, inWindow: phase === "loading" || phase === "open", search, check, open, stop };
}
