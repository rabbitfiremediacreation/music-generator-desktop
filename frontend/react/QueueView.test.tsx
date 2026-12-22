// @vitest-environment happy-dom
import { QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import type { WorkQueue } from "../types";
import { createAppQueryClient } from "./data";
import { I18nProvider } from "./i18n";
import { QueueView } from "./QueueView";

let progress: WorkQueue["progress"];
vi.mock("../backend", () => ({ backend: {
  workQueue: async () => ({ jobs: [{ id: "a", caption: "Warm jazz", status: "running", kind: "song" }], progress, downloads: [], download_limit: 2 }),
  completedWork: async () => ({ jobs: [], next_offset: null }),
} }));
afterEach(cleanup);

it.each([
  { step: null, overall_percent: 3, shown: null },
  { step: 20, overall_percent: 48, shown: "48" },
])("shows only progress that the engine reports: $shown", async ({ step, overall_percent, shown }) => {
  progress = { job_id: "a", phase: "generation", step, overall_percent };
  render(<QueryClientProvider client={createAppQueryClient()}><I18nProvider>
    <QueueView onModels={() => {}} onEngines={() => {}} />
  </I18nProvider></QueryClientProvider>);
  expect((await screen.findByRole("progressbar", { name: "Warm jazz" })).getAttribute("value")).toBe(shown);
});
