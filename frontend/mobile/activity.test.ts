import { expect, it } from "vitest";
import type { Queue } from "../types";
import { queueActivity } from "./activity";

const job = (kind: Queue["running"][number]["kind"]) => ({ id: kind, caption: "Split song", message: "separating", kind });

it("reports a running song for generation progress", () => {
  expect(queueActivity({ running: [job("song")] })).toEqual({ song: job("song"), work: undefined });
});

it("shows progress for a song rendered in another quality", () => {
  expect(queueActivity({ running: [job("quality")] }).song).toEqual(job("quality"));
});

it.each([["separation", "separating"], ["export", "exporting"]] as const)("names a running %s instead of music generation", (kind, work) => {
  expect(queueActivity({ running: [job(kind)] })).toEqual({ song: undefined, work });
});

it("reports nothing without a queue or running job", () => {
  expect(queueActivity(undefined)).toEqual({});
  expect(queueActivity({ running: [] })).toEqual({});
});
