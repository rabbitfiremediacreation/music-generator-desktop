// @vitest-environment happy-dom
import { QueryClientProvider } from "@tanstack/react-query";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import type { WorkJob, WorkQueue } from "../types";
import { createAppQueryClient } from "./data";
import { I18nProvider } from "./i18n";
import { QueueView } from "./QueueView";

let progress: WorkQueue["progress"];
const song: WorkJob = { id: "a", title: "", caption: "Warm jazz", status: "running", kind: "song" };
let job = song;
const stop = vi.hoisted(() => vi.fn(async () => true));
const stopSamples = vi.hoisted(() => vi.fn(async () => undefined));
const show = () => render(<QueryClientProvider client={createAppQueryClient()}><I18nProvider>
  <QueueView onModels={() => {}} onEngines={() => {}} />
</I18nProvider></QueryClientProvider>);
vi.mock("../training/adapters/api", () => ({ adaptersApi: { stopSamples } }));
vi.mock("../training/jobs/api", () => ({ jobsApi: { stop } }));
vi.mock("../backend", () => ({ backend: {
  workQueue: async () => ({ jobs: [job], progress, downloads: [], download_limit: 2 }),
  completedWork: async () => ({ jobs: [], next_offset: null }),
} }));
afterEach(() => { cleanup(); job = song; });

it.each([
  { step: null, overall_percent: 3, shown: null },
  { step: 20, overall_percent: 48, shown: "48" },
])("shows only progress that the engine reports: $shown", async ({ step, overall_percent, shown }) => {
  progress = { job_id: "a", phase: "generation", step, overall_percent };
  show();
  expect((await screen.findByRole("progressbar", { name: "Warm jazz" })).getAttribute("value")).toBe(shown);
});

it("stops a training instead of cancelling it", async () => {
  setLang("de");
  job = { id: "t", title: "Nachtlieder", caption: "ACE-Step 1.5 SFT", status: "running", kind: "training" };
  progress = null;
  show();
  expect(await screen.findByText(/LoRA-Training/)).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Anhalten · Nachtlieder" }));
  await waitFor(() => expect(stop).toHaveBeenCalledWith("t"));
});

it("cancels only the chosen piece of a listening comparison", async () => {
  setLang("de");
  job = { id: "s", title: "", caption: "Nachtlieder", status: "running", kind: "comparison" };
  progress = null;
  show();
  expect(await screen.findByText(/Hörvergleich/)).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Abbrechen · Nachtlieder" }));
  await waitFor(() => expect(stopSamples).toHaveBeenCalledWith(["s"]));
});
