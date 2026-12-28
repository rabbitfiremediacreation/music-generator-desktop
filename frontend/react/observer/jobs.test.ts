import { QueryClient } from "@tanstack/react-query";
import { afterEach, expect, it, vi } from "vitest";
import { activity } from "../../observer/activity";
import type { Input } from "../../observer/behavior";
import { queryKeys } from "../data";
import { followJobs } from "./jobs";

afterEach(() => vi.useRealTimers());

function setup() {
  vi.useFakeTimers();
  const client = new QueryClient();
  const input: Input = { activity: "idle", elapsed: 0, level: "alive", progress: 0, sound: 0, pointer: [0, 0], seed: 1 };
  const actor = activity(input);
  const busy = vi.fn();
  const stop = followJobs(client, actor, busy);
  const running = { id: "one", kind: "song" };
  function progress(value: number, phase = "generation") {
    client.setQueryData(queryKeys.progress, { one: { job_id: "one", overall_percent: value, step: 1, phase } });
  }
  return { client, input, actor, progress, stop, busy, running };
}

it("does not fetch data and resumes playback after listening", () => {
  const { client, input, actor, stop } = setup();
  expect(client.getQueryCache().getAll()).toHaveLength(0);
  actor.playback(true);
  actor.writing();
  vi.advanceTimersByTime(4500);
  actor.writing();
  vi.advanceTimersByTime(1000);
  expect(input.activity).toBe("writing");
  vi.advanceTimersByTime(4000);
  expect(input.activity).toBe("playing");
  actor.playback(false);
  expect(input.activity).toBe("idle");
  stop();
});

it("takes progress from snapshots and live events without restarting a gesture", () => {
  const { client, input, actor, running, progress, stop } = setup();
  client.setQueryData(queryKeys.queue, { running: [running], progress: { job_id: "one", overall_percent: 28 } });
  expect(input.progress).toBe(.28);
  input.elapsed = 3;
  actor.writing();
  actor.playback(true);
  progress(80);
  progress(34);
  expect(input).toMatchObject({ elapsed: 3, progress: .8, activity: "generating" });
  progress(100, "complete");
  expect(input.activity).toBe("done");
  vi.advanceTimersByTime(7000);
  expect(input.activity).toBe("playing");
  stop();
  progress(45);
  expect(input.activity).toBe("playing");
});

it.each([["done", "done"], ["error", "error"], ["cancelled", "cancel"]])("reacts to %s even if the queue clears first", (status, cue) => {
  const { client, input, running, stop } = setup();
  client.setQueryData(queryKeys.queue, { running: [running] });
  client.setQueryData(queryKeys.queue, { running: [] });
  client.setQueryData(["songs", "page"], { songs: [{ id: "other", status: "done" }, { id: "one", status }] });
  vi.advanceTimersByTime(1300);
  expect(input.activity).toBe(cue);
  stop();
});

it("throttles training without playing a song generation gesture", () => {
  const { client, input, busy, stop } = setup();
  client.setQueryData(queryKeys.queue, { running: [{ id: "train", kind: "training" }] });
  expect(input.activity).toBe("idle");
  expect(busy).toHaveBeenLastCalledWith(true);
  stop();
});

it("ignores a stale queue snapshot after a terminal song update", () => {
  const { client, input, running, stop } = setup();
  client.setQueryData(queryKeys.queue, { running: [running] });
  client.setQueryData(queryKeys.song("one"), { id: "one", status: "error" });
  client.setQueryData(queryKeys.queue, { running: [running] });
  expect(input.activity).toBe("error");
  client.setQueryData(queryKeys.queue, { running: [] });
  client.setQueryData(queryKeys.queue, { running: [running] });
  expect(input.activity).toBe("generating");
  stop();
});

it("resumes idle when repeated empty snapshots have no terminal song data", () => {
  const { client, input, running, stop } = setup();
  client.setQueryData(queryKeys.queue, { running: [running] });
  client.setQueryData(queryKeys.queue, { running: [] });
  vi.advanceTimersByTime(900);
  client.setQueryData(queryKeys.queue, { running: [] });
  vi.advanceTimersByTime(400);
  expect(input.activity).toBe("idle");
  stop();
});

it("keeps live progress while a letter sinks or rises and resumes the job", () => {
  const { actor, input, stop } = setup();
  actor.progress("one", .2);
  actor.moveLetter("trash");
  actor.progress("one", .55);
  expect(input.activity).toBe("trash");
  vi.advanceTimersByTime(5000);
  expect(input).toMatchObject({ activity: "generating", progress: .55 });
  actor.moveLetter("restore");
  expect(input.activity).toBe("restore");
  actor.finish("one", "done");
  vi.advanceTimersByTime(5000);
  expect(input.activity).toBe("done");
  stop();
});
