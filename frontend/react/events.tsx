import { useEffect, useState, type ReactNode } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { JobProgress, Queue } from "../types";
import { flashProgressKey } from "../flash/api";
import { jobsKey } from "../training/jobs/data";
import { queryKeys } from "./data";

type RefreshScope = "library" | "work";
const prioritize = (pending: RefreshScope | undefined, scope: RefreshScope) => pending === "library" ? pending : scope;

/** Own subscriptions for the window, including registrations resolving after teardown. */
export function EventBridge({ children }: { children: ReactNode }) {
  const client = useQueryClient();
  const [ready, setReady] = useState(false);
  useEffect(() => {
    let stopped = false, connected = false, refreshing = false, failed = false;
    let pending: RefreshScope | undefined;
    let scheduled: RefreshScope | undefined;
    let initialized = false;
    let listeners: UnlistenFn[] = [];
    let changed: ReturnType<typeof setTimeout> | undefined;
    let fallback: ReturnType<typeof setTimeout> | undefined;
    let reconnect: ReturnType<typeof setTimeout> | undefined;
    const library = (key: readonly unknown[]) => ["songs", "song", "folders", "queue", "stem-mixes"].includes(String(key[0]));
    const work = (key: readonly unknown[]) => key[0] === queryKeys.workQueue[0] && key[1] === queryKeys.workQueue[1];
    const recordProgress = (value: JobProgress) => client.setQueryData<Record<string, JobProgress>>(queryKeys.progress, previous => {
      if ((previous?.[value.job_id]?.sequence ?? -1) >= value.sequence) return previous;
      return { ...previous, [value.job_id]: value };
    });
    const unsubscribe = client.getQueryCache().subscribe(event => {
      if (event.type === "updated" && library(event.query.queryKey)) {
        failed = client.getQueryCache().findAll({ predicate: query => library(query.queryKey) && query.getObserversCount() > 0 && query.state.status === "error" }).length > 0;
        scheduleFallback();
      }
      if (event.type !== "updated" || event.action.type !== "success" || event.query.queryKey[0] !== "queue") return;
      const queue = event.query.state.data as Queue;
      if (!queue?.running) return;
      if (queue.progress) recordProgress(queue.progress);
      client.setQueryData<Record<string, JobProgress>>(queryKeys.progress, previous => Object.fromEntries(
        Object.entries(previous ?? {}).filter(([id]) => queue.running.some(song => song.id === id)),
      ));
    });
    function scheduleFallback() {
      clearTimeout(fallback);
      if (!stopped && (!connected || failed)) fallback = setTimeout(refresh, 1500);
    }
    /** Reloads shown views and marks all others as outdated. Reads of closed views are cancelled first, or their late results would pass for current. */
    async function refresh(scope: RefreshScope = "library") {
      if (stopped) return;
      pending = prioritize(pending, scope);
      if (refreshing) return;
      refreshing = true;
      try {
        while (pending && !stopped) {
          const matches = pending === "library" ? library : work;
          pending = undefined;
          const predicate = (query: { queryKey: readonly unknown[] }) => matches(query.queryKey);
          const fetching = client.getQueryCache().findAll({ predicate: query => predicate(query) && query.state.fetchStatus === "fetching" }).length > 0;
          if (fetching) await client.refetchQueries({ type: "active", predicate }, { cancelRefetch: false });
          await client.cancelQueries({ type: "inactive", predicate });
          if (!stopped) await client.invalidateQueries({ predicate }, { cancelRefetch: false, throwOnError: true });
        }
      } catch { failed = true; }
      finally { refreshing = false; scheduleFallback(); }
    }
    function scheduleRefresh(scope: RefreshScope) {
      scheduled = prioritize(scheduled, scope);
      if (changed) return;
      changed = setTimeout(() => {
        changed = undefined;
        const scope = scheduled;
        scheduled = undefined;
        void refresh(scope);
      }, 100);
    }
    const invalidate = (keys: string[]) => { keys.forEach(key => { void client.invalidateQueries({ queryKey: [key] }); }); };
    /** Ask again. A running request may have read the old state, so its result must not count. */
    const askAgain = (key: string) => {
      void client.cancelQueries({ queryKey: [key] });
      invalidate([key]);
    };
    const modelsChanged = () => {
      invalidate(["settings", "models", "generation-policy", "health"]);
      askAgain("song-text-budget");
    };
    const scheduleReconnect = () => {
      clearTimeout(reconnect);
      if (!stopped) reconnect = setTimeout(() => { void connect(); }, 3000);
    };
    async function connect() {
      const attached: UnlistenFn[] = [];
      const handlers: [string, (payload: unknown) => void][] = [
        ["library-changed", () => { scheduleRefresh("library"); invalidate(["model-runs"]); }],
        ["work-queue-changed", () => scheduleRefresh("work")],
        ["training-changed", () => invalidate([jobsKey])],
        ["generation-progress", payload => {
          recordProgress(payload as JobProgress);
          scheduleRefresh("work");
        }],
        ["master-tracks-changed", () => ["master-tracks", "master-proposal"].forEach(askAgain)],
        ["settings-changed", modelsChanged],
        ["models-changed", modelsChanged],
        ["setup-progress", payload => { client.setQueryData(["setup", "progress"], payload); }],
        ["cuda-progress", payload => { client.setQueryData(["cuda", "progress"], payload); }],
        ["cuda-stage", payload => { client.setQueryData(["cuda", "stage"], payload); }],
        ["setup-stage", payload => { client.setQueryData(["setup", "stage"], payload); }],
        ["model-download-progress", payload => { client.setQueryData(["models", "progress"], payload); }],
        ["vision-download-progress", payload => { client.setQueryData(["models", "vision-progress"], payload); }],
        ["lora-download-progress", payload => { client.setQueryData(["models", "lora-progress"], payload); }],
        ["cover-art-download-progress", payload => { client.setQueryData(["models", "cover-art-progress"], payload); }],
        ["voice-model-download-progress", payload => { client.setQueryData(["models", "voice-model-progress"], payload); }],
        ["engine-download-progress", payload => { client.setQueryData(["engines", "progress"], payload); }],
        ["flash-install-progress", payload => { client.setQueryData(flashProgressKey, payload); }],
        ["import-progress", payload => { client.setQueryData(["import", "progress"], payload); }],
        ["models-folder-progress", payload => { client.setQueryData(["models_folder", "progress"], payload); }],
        ["media-folder-progress", payload => { client.setQueryData(["media_folder", "progress"], payload); }],
        ["master-curves-changed", () => askAgain("master-curves")],
      ];
      try {
        for (const [name, handler] of handlers) {
          const off = await listen(name, ({ payload }) => { if (!stopped) handler(payload); });
          if (stopped) { off(); attached.forEach(remove => remove()); return; }
          attached.push(off);
        }
        listeners.forEach(off => off()); listeners = attached; connected = true;
        scheduleFallback(); clearTimeout(reconnect);
      } catch {
        attached.forEach(off => off()); connected = false; scheduleReconnect(); scheduleFallback();
      }
      if (!stopped) { setReady(true); if (initialized && connected) void refresh(); initialized = true; }
    }
    const onFocus = () => { void refresh(); invalidate(["health", jobsKey]); };
    window.addEventListener("focus", onFocus);
    void connect();
    return () => {
      stopped = true; unsubscribe();
      clearTimeout(changed); clearTimeout(fallback); clearTimeout(reconnect);
      listeners.forEach(off => off());
      window.removeEventListener("focus", onFocus);
    };
  }, [client]);
  return ready ? children : null;
}
