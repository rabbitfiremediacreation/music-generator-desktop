import type { Activity, Input } from "./behavior";

type Outcome = "done" | "error" | "cancelled";

/** Resume active work or playback when a short library gesture ends. */
export function activity(state: Input) {
  let job: string | undefined;
  let playing = false;
  let timeout: ReturnType<typeof setTimeout>;
  function change(next: Activity) {
    clearTimeout(timeout);
    if (state.activity === next) return;
    if (next === "idle") state.idleRun = (state.idleRun ?? 0) + 1;
    state.activity = next;
    state.elapsed = 0;
  }
  function resume() {
    change(job ? "generating" : playing ? "playing" : "idle");
  }
  function react(next: Activity, seconds: number) {
    change(next);
    timeout = setTimeout(resume, seconds * 1000);
  }
  return {
    moveLetter(move: "trash" | "restore") { react(move, 5); },
    writing() { if (!job) react("writing", 5); },
    playback(active: boolean) {
      playing = active;
      if (!job && (active || state.activity === "playing")) resume();
    },
    progress(id: string, value: number) {
      state.progress = job === id ? Math.max(value, state.progress) : value;
      if (job !== id) state.elapsed = 0;
      job = id;
      if (state.activity !== "trash" && state.activity !== "restore") change("generating");
    },
    finish(id: string, result?: Outcome) {
      if (job !== id) return;
      job = undefined;
      if (result) react(result === "cancelled" ? "cancel" : result, 7);
      else resume();
    },
    get job() { return job; },
    stop() { clearTimeout(timeout); },
  };
}

export type ActivityController = ReturnType<typeof activity>;
