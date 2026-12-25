// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it } from "vitest";
import { cleanup, render, screen } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { setLang } from "../../i18n.js";
import type { Queue } from "../../types";
import { queryKeys } from "../data";
import { I18nProvider } from "../i18n";
import { GenerationStatus, useGenerationStatus } from "./GenerationStatus";

beforeEach(() => setLang("de"));
afterEach(cleanup);

function queue(kind: Queue["running"][number]["kind"]): Queue {
  return {
    running: [{ id: "job", caption: "Split song", message: "separating", kind }],
    queued: 0, active: true, progress: null, library: { count: 0, bytes: 0 },
  };
}

function Busy() {
  return <output>{String(useGenerationStatus().active)}</output>;
}

function renderStatus(value: Queue) {
  const client = new QueryClient({ defaultOptions: { queries: { staleTime: Infinity, retry: false } } });
  client.setQueryData(queryKeys.queue, value);
  return render(<QueryClientProvider client={client}><I18nProvider><GenerationStatus /><Busy /></I18nProvider></QueryClientProvider>);
}

it("does not announce music generation while only a track separation runs", () => {
  renderStatus(queue("separation"));
  expect(screen.queryByText("Musik wird generiert")).toBeNull();
  expect(screen.getByRole("status").textContent).toBe("true");
});

it("calls a training by its name", () => {
  renderStatus(queue("training"));
  expect(screen.getAllByText("LoRA-Training").length).toBeGreaterThan(0);
  expect(screen.queryByText("Musik wird generiert")).toBeNull();
});

it("announces music generation for a running song", () => {
  renderStatus(queue("song"));
  expect(screen.getAllByText("Musik wird generiert").length).toBeGreaterThan(0);
});
