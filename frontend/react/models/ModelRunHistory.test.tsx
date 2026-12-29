// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { compatibilityIssueUrl } from "../../compatibility-report";
import { setLang } from "../../i18n.js";
import type { ModelRunSummary } from "../../types";
import { createAppQueryClient } from "../data";
import { I18nProvider } from "../i18n";
import { standard } from "../setup/fixtures";
import { ModelRunHistory } from "./ModelRunHistory";

const mocks = vi.hoisted(() => ({ modelRuns: vi.fn(), modelRunReport: vi.fn(), openUrl: vi.fn(), writeText: vi.fn() }));
vi.mock("../../backend", () => ({ backend: mocks }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: mocks.openUrl }));
vi.mock("../ActivityStatus", () => ({ ActivityStatus: () => null }));

const report = "GPU: Radeon 780M (integrated)";
const summary = (values: Partial<ModelRunSummary>): ModelRunSummary => ({ selection: standard, completed: null, out_of_memory: null, ...values });

beforeEach(() => {
  vi.resetAllMocks(); setLang("de");
  HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  mocks.modelRunReport.mockResolvedValue(report);
  mocks.openUrl.mockResolvedValue(undefined);
  vi.stubGlobal("navigator", { ...navigator, clipboard: { writeText: mocks.writeText } });
});
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

function mount(runs: ModelRunSummary[]) {
  mocks.modelRuns.mockResolvedValue(runs);
  return render(<QueryClientProvider client={createAppQueryClient()}><I18nProvider><ModelRunHistory selection={standard} /></I18nProvider></QueryClientProvider>);
}

async function openReport() {
  mount([summary({ completed: { duration_seconds: 60 } })]);
  fireEvent.click(await screen.findByRole("button", { name: "Erfahrung melden…" }));
  const dialog = within(await screen.findByRole("dialog"));
  await dialog.findByDisplayValue(report);
  return dialog;
}

it("shows the longest success and the open memory failure", async () => {
  mount([summary({ completed: { duration_seconds: 180 }, out_of_memory: { duration_seconds: 420 } })]);
  expect(await screen.findByText("Lief auf diesem Computer, bis 3:00 Min.")).toBeTruthy();
  expect(screen.getByText("Speicher reichte nicht für einen Song mit 7:00 Min.")).toBeTruthy();
});

it("names neither a length the model chose nor a success that never happened", async () => {
  mount([summary({ completed: { duration_seconds: null } })]);
  expect(await screen.findByText("Lief auf diesem Computer")).toBeTruthy();
  cleanup();
  mount([summary({})]);
  expect(await screen.findByText("Mit diesem Modell wurde hier noch kein Song fertig.")).toBeTruthy();
});

it("stays hidden for a model without runs", async () => {
  const { container } = mount([{ ...summary({}), selection: { ...standard, synthesis: "other.gguf" } }]);
  await waitFor(() => expect(mocks.modelRuns).toHaveBeenCalled());
  expect(container.textContent).toBe("");
});

it("shows the report and the transmission notice before anything is opened", async () => {
  const dialog = await openReport();
  const open = dialog.getByRole("button", { name: /Auf GitHub öffnen/ });
  expect(document.getElementById(open.getAttribute("aria-describedby")!)?.textContent).toContain("überträgt genau diesen Text an GitHub");
  expect(mocks.openUrl).not.toHaveBeenCalled();
});

it("opens GitHub only on click and with exactly the edited text", async () => {
  const dialog = await openReport();
  fireEvent.change(dialog.getByRole("textbox"), { target: { value: "GPU: hidden" } });
  expect(mocks.openUrl).not.toHaveBeenCalled();
  fireEvent.click(dialog.getByRole("button", { name: /Auf GitHub öffnen/ }));
  await waitFor(() => expect(mocks.openUrl).toHaveBeenCalledExactlyOnceWith(compatibilityIssueUrl("GPU: hidden")));
});

it("keeps the edited report when the model selection changes underneath", async () => {
  mocks.modelRuns.mockResolvedValue([summary({ completed: { duration_seconds: 60 } })]);
  const client = createAppQueryClient();
  const view = (synthesis: string) => <QueryClientProvider client={client}><I18nProvider><ModelRunHistory selection={{ ...standard, synthesis }} /></I18nProvider></QueryClientProvider>;
  const { rerender } = render(view(standard.synthesis));
  fireEvent.click(await screen.findByRole("button", { name: "Erfahrung melden…" }));
  await screen.findByDisplayValue(report);
  fireEvent.change(screen.getByRole("textbox"), { target: { value: "my edit" } });
  rerender(view("other.gguf"));
  expect(screen.getByDisplayValue("my edit")).toBeTruthy();
  expect(mocks.modelRunReport).toHaveBeenCalledExactlyOnceWith(standard);
});

it("blocks an overlong link but still allows copying", async () => {
  const dialog = await openReport(), text = "x".repeat(2500);
  mocks.writeText.mockResolvedValue(undefined);
  fireEvent.change(dialog.getByRole("textbox"), { target: { value: text } });
  expect(dialog.getByRole("button", { name: /Auf GitHub öffnen/ }).hasAttribute("disabled")).toBe(true);
  fireEvent.click(dialog.getByRole("button", { name: "Text kopieren" }));
  await dialog.findByText("Text kopiert.");
  expect(mocks.writeText).toHaveBeenCalledExactlyOnceWith(text);
  expect(mocks.openUrl).not.toHaveBeenCalled();
});
