import { useQuery } from "@tanstack/react-query";
import { useEffect, useEffectEvent, useRef, useState } from "react";
import { settingsQuery } from "../../react/data";
import type { Deck } from "../deck";
import type { InsertRoute } from "../live/bridge";
import { insertApi } from "./api";
import { sameEffect, type MasterEffect } from "./types";
import type { useMasterEffect } from "./useMasterEffect";

let requests = Date.now();

/** Loading foreign code requires a click, even when a song already names an installed effect.
 * A parameter change updates the recipe without rebuilding the running instance. */
export function useLiveInsert(song: string, deck: Deck | null, choice: ReturnType<typeof useMasterEffect>, disabled: boolean) {
  const enabled = useQuery(settingsQuery()).data?.labs_vst3 === true;
  const [live, setLive] = useState(true);
  const [selection, select] = useState<MasterEffect>();
  const openOnReady = useRef(false);
  const [route, setRoute] = useState<InsertRoute>();
  const [editor, setEditor] = useState(false);
  const [late, setLate] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const current = useRef<number>(null);
  const available = !!deck && enabled && live && !disabled;
  const { effect, pick } = choice;
  const wanted = available && effect && selection && sameEffect(selection, effect) ? selection : undefined;
  const selected = useEffectEvent(() => choice.effect!);

  useEffect(() => {
    if (!deck || !wanted) return;
    const plugin = selected();
    const request = ++requests;
    current.current = request;
    const stop = () => {
      if (current.current !== request) return;
      current.current = null;
      void insertApi.stop(request).catch(() => {});
    };
    const fail = (cause: unknown) => {
      if (current.current !== request) return;
      stop();
      setError(cause);
      select(undefined);
    };
    window.addEventListener("pagehide", stop);
    void insertApi.start(song, plugin, deck.context.sampleRate, request, change => {
      if (current.current !== request) return;
      if (change === "opened" || change === "closed") setEditor(change === "opened");
      else if (change === "no_window") setError(new Error("effect_no_window"));
      else if ("settings" in change) pick({ ...plugin, state: change.settings });
      else {
        const latency = change.ready;
        if (!Number.isInteger(latency) || latency < 0 || latency > deck.context.sampleRate * 4) {
          return fail(new Error("effect_processing"));
        }
        setRoute({ request, latency, process: insertApi.process, fail, late: setLate });
        if (openOnReady.current) void insertApi.window(request, true).catch(fail);
        openOnReady.current = false;
      }
    }).catch(fail);
    return () => {
      window.removeEventListener("pagehide", stop);
      stop();
      setRoute(undefined);
      setEditor(false);
      setLate(false);
    };
  }, [deck, wanted, song, pick]);

  function activate(effect: MasterEffect | null, show = false) {
    setError(null);
    openOnReady.current = show;
    select(effect ?? undefined);
  }

  function windowAction() {
    if (!route && effect) activate(effect, true);
    else if (route) void insertApi.window(route.request, !editor).catch(route.fail);
  }

  async function snapshot() {
    if (!effect || !route || !wanted) return effect ?? undefined;
    const state = await insertApi.settings(route.request);
    if (current.current !== route.request) throw new Error("effect_settings");
    const updated = { ...effect, state };
    pick(updated);
    return updated;
  }

  async function toggle() {
    if (live && route) {
      try { await snapshot(); }
      catch (cause) { route.fail(cause); return; }
    }
    setLive(!live);
  }

  return {
    enabled, available, live, toggle, activate, windowAction, snapshot, editor, late, error,
    route: wanted ? route : undefined, loading: !!wanted && !route,
  };
}

export type LiveInsert = ReturnType<typeof useLiveInsert>;
