// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it } from "vitest";
import { setLang, t } from "../../i18n.js";
import type { Queue } from "../../types";
import { queryKeys } from "../data";
import { GenerationStatus } from "./GenerationStatus";

beforeEach(() => setLang("de"));
afterEach(cleanup);

function renderWith(running: Queue["running"]) {
  const client = new QueryClient({ defaultOptions: { queries: { staleTime: Infinity, retry: false } } });
  client.setQueryData<Queue>(queryKeys.queue, { running, queued: 0, active: true, progress: null, library: { count: 0, bytes: 0 } });
  render(<QueryClientProvider client={client}><GenerationStatus /></QueryClientProvider>);
}

it.each([
  ["song", "desktop_progress_generation"],
  ["separation", "desktop_progress_separation"],
  ["export", "desktop_progress_export"],
] as const)("names a running %s job in the status line", (kind, key) => {
  renderWith([{ id: "job", kind, caption: "Song", message: null }]);
  expect(screen.getByRole("progressbar", { name: t(key) })).toBeTruthy();
  expect(screen.getByTitle(t(key))).toBeTruthy();
});

it("does not call a running separation a music generation", () => {
  renderWith([{ id: "job", kind: "separation", caption: "Song", message: "separating" }]);
  expect(screen.queryByText("Musik wird generiert")).toBeNull();
  expect(screen.getByText("Spuren werden getrennt")).toBeTruthy();
});
