import type { QueryClient } from "@tanstack/react-query";
import { knownPercent } from "../../GenerationActivity";
import type { ActivityController } from "../../observer/activity";
import type { JobProgress, Queue, Song, SongPage } from "../../types";
import { queryKeys } from "../data";

/** Follow the existing event bridge without fetching jobs or opening a second listener. */
export function followJobs(client: QueryClient, actor: ActivityController, busy: (active: boolean) => void) {
  let pending: ReturnType<typeof setTimeout> | undefined;
  let finished: string | undefined;
  function finish(id: string, result?: Parameters<ActivityController["finish"]>[1]) {
    clearTimeout(pending);
    pending = undefined;
    finished = result ? id : undefined;
    actor.finish(id, result);
  }
  function queue() {
    const snapshot = client.getQueryData<Queue>(queryKeys.queue);
    const live = client.getQueryData<Record<string, JobProgress>>(queryKeys.progress);
    const running = snapshot?.running ?? [];
    const song = running.find(job => job.kind === "song" || job.kind === "quality");
    const id = song?.id ?? (!running.length ? Object.keys(live ?? {})[0] : undefined);
    busy(Boolean(running.length || id));
    if (!id) {
      finished = undefined;
      const previous = actor.job;
      if (previous && !pending) pending = setTimeout(() => finish(previous), 1200);
      return;
    }
    if (finished === id) return;
    clearTimeout(pending);
    pending = undefined;
    finished = undefined;
    const progress = live?.[id] ?? (snapshot?.progress?.job_id === id ? snapshot.progress : null);
    actor.progress(id, (knownPercent(progress) ?? 0) / 100);
    if (progress?.phase === "complete") finish(id, "done");
  }
  queue();
  const unsubscribe = client.getQueryCache().subscribe(event => {
    if (event.type !== "updated" || event.action.type !== "success") return;
    const [key, detail] = event.query.queryKey;
    if ((key === "queue" && !detail) || key === "generation-progress") return queue();
    if (!actor.job || (key !== "songs" && key !== "song")) return;
    const data = event.query.state.data as SongPage | Song[] | Song | null;
    if (!data) return;
    const songs = Array.isArray(data) ? data : "songs" in data ? data.songs : [data];
    const song = songs.find(item => item.id === actor.job);
    if (song && song.status !== "running" && song.status !== "queued") finish(song.id, song.status);
  });
  return () => { unsubscribe(); clearTimeout(pending); };
}
