// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { renderFlash } from "../../flash/test-support";
import { setLang } from "../../i18n.js";
import { invalidateModels } from "../../react/models/model-state";
import { JobCard } from "../jobs/JobCard";
import type { Job } from "../jobs/types";
import type { ComparisonOffer, Sample } from "./types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), confirm: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: mocks.confirm }));

const job = (patch: Partial<Job> = {}): Job => ({
  id: "job", dataset_id: "set", trainer: "stable-audio-3", trainer_name: "Stable Audio 3 Small Music", status: "done", phase: "train", completed: 250, total: 250,
  options: { rank: 16, alpha: 16, steps: 250, learning_rate: 0.0001, batch_size: 1, seed: 42, checkpoint_every: 50 },
  error: null, error_clip: null, seconds: 0, peak_memory_bytes: null, created_at: "2026-12-25T10:00:00Z", finished_at: null,
  checkpoints: [50, 100, 150, 200, 250], losses: [], held_out: [], samples: [], license: "training_license_stable_audio_3", ...patch,
});
const sample = (id: string, step: number | null, patch: Partial<Sample> = {}): Sample =>
  ({ id, step, prompt: "neutral", strength: step && 1, caption: "Quiet piano", status: "done", error: null, ...patch });
let offer: ComparisonOffer, failure: string | null;
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args);
const button = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>("button", { name });
const box = (name: string) => screen.getByRole<HTMLInputElement>("checkbox", { name });
const card = (item: Job, visible = true) => <JobCard job={item} dataset="Küstennacht" visible={visible} />;
const openComparison = () => {
  const details = screen.getByText("Hörvergleich").closest("details")!;
  details.open = true;
  fireEvent(details, new Event("toggle"));
};

beforeEach(() => {
  setLang("de");
  offer = { problem: null, held_out: { recording: "Low Tide", caption: "Slow ambient piece" } };
  failure = null;
  mocks.confirm.mockReset().mockResolvedValue(true);
  mocks.invoke.mockReset().mockImplementation(async (command: string, args: Record<string, unknown>) => {
    if (failure) throw new Error(failure);
    if (command === "training_comparison_offer") return offer;
    if (command === "training_sample_audio") return `${String(args.id)}.wav`;
    if (command === "training_take_over") return { id: "a", source: { repository: args.name, revision: "a", directory: "", local: true } };
    return null;
  });
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); });

it("takes over the result under a suggested name and shows the license first", async () => {
  renderFlash(card(job()));
  fireEvent.click(button("Ergebnis übernehmen"));
  const dialog = within(screen.getByRole("dialog"));
  const name = dialog.getByLabelText<HTMLInputElement>("Name");
  expect(name.value).toBe("Küstennacht · Stable Audio 3 Small Music · 250");
  expect(dialog.getByText(/Stability AI Community License/)).toBeTruthy();
  fireEvent.change(name, { target: { value: " Küste " } });
  fireEvent.click(dialog.getByRole("button", { name: "Übernehmen" }));
  expect(await dialog.findByText("„Küste“ steht jetzt bei den LoRAs von Stable Audio 3 Small Music zur Auswahl.")).toBeTruthy();
  expect(calls("training_take_over")).toEqual([{ job: "job", step: 250, name: "Küste" }]);
});

it("takes over a single checkpoint of a stopped training and explains a failure", async () => {
  failure = "training_adapter_missing";
  renderFlash(card(job({ status: "stopped", checkpoints: [50, 100] })));
  expect(screen.queryByRole("button", { name: "Ergebnis übernehmen" })).toBeNull();
  fireEvent.click(button("Zwischenstand von Schritt 50 übernehmen"));
  const dialog = within(screen.getByRole("dialog"));
  fireEvent.click(dialog.getByRole("button", { name: "Übernehmen" }));
  expect(await dialog.findByRole("alert")).toBeTruthy();
  expect(dialog.getByRole("alert").textContent).not.toContain("training_adapter_missing");
  expect(calls("training_take_over")).toMatchObject([{ step: 50 }]);
});

it("does not compare while the training still changes", () => {
  renderFlash(card(job({ status: "running" })));
  expect(screen.queryByText("Hörvergleich")).toBeNull();
});

it("compares at most three adapters with the test recording and an own description", async () => {
  renderFlash(card(job()));
  openComparison();
  expect(await screen.findByText("Slow ambient piece")).toBeTruthy();
  expect(box("Schritt 150").checked && box("Ergebnis · Schritt 250").checked).toBe(true);
  expect(screen.getByText("Erzeugt 6 kurze Stücke.")).toBeTruthy();
  fireEvent.click(box("Schritt 50"));
  expect(box("Schritt 100").disabled).toBe(true);
  fireEvent.click(box("Schritt 150"));
  fireEvent.change(screen.getByLabelText("Eigene Beschreibung"), { target: { value: "Quiet piano" } });
  expect(button("Vergleich erzeugen").disabled).toBe(false);
  fireEvent.submit(button("Vergleich erzeugen").form!);
  await waitFor(() => expect(calls("training_compare")).toEqual([{ job: "job", request: { steps: [250, 50], strength: 1, neutral: "Quiet piano" } }]));
});

it("compares the recommended step with the result first", async () => {
  renderFlash(card(job({ held_out: [[0, 0.9], [50, 0.8], [100, 0.7], [150, 0.75], [200, 0.8], [250, 0.85]] })));
  openComparison();
  await waitFor(() => expect(box("Empfohlen · Schritt 100").checked && box("Ergebnis · Schritt 250").checked).toBe(true));
  expect(box("Schritt 150").checked).toBe(false);
});

it("says what is missing until it is installed", async () => {
  offer = { problem: "training_comparison_model", held_out: null };
  const { client } = renderFlash(card(job()));
  openComparison();
  expect(await screen.findByText(/fehlt das passende Modell/)).toBeTruthy();
  expect(screen.getByText(/keine Testaufnahme/)).toBeTruthy();
  expect(button("Vergleich erzeugen").disabled).toBe(true);
  offer = { problem: null, held_out: null };
  await act(() => invalidateModels(client));
  await waitFor(() => expect(button("Vergleich erzeugen").disabled).toBe(false));
  expect(screen.queryByText(/fehlt das passende Modell/)).toBeNull();
});

it("changes between the versions at the same position", async () => {
  const play = vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue();
  const pause = vi.spyOn(HTMLMediaElement.prototype, "pause").mockReturnValue();
  const item = job({ samples: [sample("plain", null), sample("late", 250)] });
  const { update } = renderFlash(card(item));
  const plain = await screen.findByLabelText<HTMLAudioElement>("Ohne Adapter", { selector: "audio" });
  const late = await screen.findByLabelText<HTMLAudioElement>("Ergebnis · Schritt 250", { selector: "audio" });
  vi.spyOn(plain, "paused", "get").mockReturnValue(false);
  plain.currentTime = 7.5;
  fireEvent.click(button("Ergebnis · Schritt 250"));
  expect(late.currentTime).toBe(7.5);
  expect(play.mock.contexts).toEqual([late]);
  expect(button("Ergebnis · Schritt 250").getAttribute("aria-pressed")).toBe("true");
  expect(plain.closest("div")!.hidden).toBe(true);
  expect(button("Ergebnis · Schritt 250 übernehmen")).toBeTruthy();
  pause.mockClear();
  update(card(item, false));
  expect(pause.mock.contexts).toEqual(expect.arrayContaining([plain, late]));
});

it("shows the progress, cancels what is left and keeps finished pieces", async () => {
  renderFlash(card(job({ samples: [sample("a", null), sample("b", 150, { status: "running" }), sample("c", 250, { status: "queued" })] })));
  expect(screen.getByText("1 von 3 fertig")).toBeTruthy();
  expect(button("Ohne Adapter").disabled).toBe(false);
  expect(button(/^Schritt 150 ?Läuft/).disabled).toBe(true);
  fireEvent.click(button("Abbrechen"));
  await waitFor(() => expect(calls("training_stop_samples")).toEqual([{ samples: ["b", "c"] }]));
});

it("explains a failed piece and deletes the comparison only after a confirmation", async () => {
  mocks.confirm.mockResolvedValueOnce(false);
  renderFlash(card(job({ samples: [sample("a", null), sample("b", 250, { status: "error", error: "lora_missing" })] })));
  expect(screen.getByText(/Dieses Stück konnte nicht erzeugt werden/)).toBeTruthy();
  fireEvent.click(button("Vergleich löschen"));
  await waitFor(() => expect(mocks.confirm).toHaveBeenCalledOnce());
  await waitFor(() => expect(button("Vergleich löschen").disabled).toBe(false));
  expect(calls("training_delete_comparison")).toEqual([]);
  fireEvent.click(button("Vergleich löschen"));
  await waitFor(() => expect(calls("training_delete_comparison")).toEqual([{ job: "job" }]));
});
