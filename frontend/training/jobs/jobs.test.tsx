// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { renderFlash } from "../../flash/test-support";
import { setLang } from "../../i18n.js";
import type { Queue } from "../../types";
import { Trainings } from "./Trainings";
import type { Check, Job, Length, Options, Trainer } from "./types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), confirm: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: mocks.confirm }));

const options = (steps: number): Options => ({ rank: 32, alpha: 64, steps, learning_rate: 0.0001, batch_size: 1, seed: 42, checkpoint_every: 50 });
const lengths = ([["short", 100], ["normal", 250], ["long", 500]] as [Length, number][]).map(([length, steps]) => ({ length, options: options(steps) }));
const ace: Trainer = { id: "ace-step", name: "ACE-Step 1.5 SFT", license: "training_license_ace_step", minimum_memory: 24 * 1024 ** 3, lengths };
const job = (patch: Partial<Job> = {}): Job => ({
  id: "job", dataset_id: "set", trainer: "ace-step", trainer_name: ace.name, options: options(250), status: "running", phase: "train", completed: 120, total: 250,
  error: null, error_clip: null, seconds: 0, peak_memory_bytes: null, created_at: "2026-12-25T10:00:00Z", finished_at: null, checkpoints: [], losses: [], held_out: [], samples: [], license: "training_license_ace_step", ...patch,
});
let trainers: Trainer[], jobs: Job[], check: Check, expert: boolean, queue: Pick<Queue, "running" | "queued">;
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args);
const button = (name: string) => screen.getByRole<HTMLButtonElement>("button", { name });
const show = (ready = true, heldOut = true) => renderFlash(<Trainings dataset="set" name="Küstennacht" ready={ready} clips={5} heldOut={heldOut} visible />);

beforeEach(() => {
  setLang("de");
  trainers = [ace]; jobs = []; expert = false; queue = { running: [], queued: 0 };
  check = { problems: [], warnings: [], required_bytes: 1.6e9, free_bytes: 300e9, download_bytes: 0 };
  mocks.confirm.mockReset().mockResolvedValue(true);
  mocks.invoke.mockReset().mockImplementation(async (command: string) => {
    switch (command) {
      case "training_trainers": return trainers;
      case "training_check": return check;
      case "training_jobs": return jobs;
      case "get_settings": return { expert_mode: expert };
      case "queue": return { ...queue, active: false, progress: null, library: { count: 0, bytes: 0 } };
      default: return null;
    }
  });
});
afterEach(cleanup);

it("says plainly that no trainer is installed", async () => {
  trainers = [];
  show();
  expect(await screen.findByText(/noch keiner installiert/)).toBeTruthy();
  expect(screen.queryByRole("button")).toBeNull();
});

it("starts with one of three lengths and hides the raw options", async () => {
  show();
  fireEvent.click(await screen.findByRole("radio", { name: /Lang/ }));
  expect(screen.getByText("Jeder Ausschnitt wird etwa 100-mal trainiert.")).toBeTruthy();
  expect(screen.getByText("Braucht mindestens 24 GB Arbeitsspeicher.")).toBeTruthy();
  expect(screen.queryByText("Erweiterte Einstellungen")).toBeNull();
  await waitFor(() => expect(button("Training starten").disabled).toBe(false));
  fireEvent.click(button("Training starten"));
  await waitFor(() => expect(calls("training_start")).toEqual([{ dataset: "set", trainer: "ace-step", options: options(500) }]));
});

it("asks for the memory and starts with the id of the chosen model", async () => {
  trainers = [ace, { ...ace, id: "ace-step-xl", name: "ACE-Step 1.5 XL SFT", minimum_memory: 32 * 1024 ** 3 }];
  check = { ...check, warnings: ["training_memory_tight"] };
  show();
  fireEvent.change(await screen.findByRole("combobox", { name: "Modell" }), { target: { value: "ace-step-xl" } });
  expect(screen.getByText("Braucht mindestens 32 GB Arbeitsspeicher.")).toBeTruthy();
  expect(await screen.findByText(/Arbeitsspeicher dieses Geräts ist für dieses Modell knapp/)).toBeTruthy();
  await waitFor(() => expect(button("Training starten").disabled).toBe(false));
  fireEvent.click(button("Training starten"));
  await waitFor(() => expect(calls("training_start")).toEqual([{ dataset: "set", trainer: "ace-step-xl", options: options(250) }]));
});

it("explains why a test recording helps only if there is none", async () => {
  show(true, false);
  expect(await screen.findByText(/mindestens eine Aufnahme auf „Hörtest“/)).toBeTruthy();
  cleanup();
  show();
  await screen.findByRole("radio", { name: /Lang/ });
  expect(screen.queryByText(/mindestens eine Aufnahme auf „Hörtest“/)).toBeNull();
});

it("lets experts change the raw options until they choose another length", async () => {
  expert = true;
  show();
  fireEvent.change(await screen.findByLabelText("Rang"), { target: { value: "8" } });
  await waitFor(() => expect(calls("training_check").at(-1)).toEqual({ dataset: "set", trainer: "ace-step", options: { ...options(250), rank: 8 } }));
  fireEvent.click(screen.getByRole("radio", { name: /Kurz/ }));
  expect(screen.getByLabelText<HTMLInputElement>("Rang").value).toBe("32");
});

it("offers the missing weights and starts once they are there", async () => {
  check = { ...check, problems: ["training_weights_missing"], download_bytes: 3.2e9 };
  show();
  fireEvent.click(await screen.findByRole("button", { name: "Gewichte laden (3,2 GB)" }));
  check = { ...check, problems: [], download_bytes: 0 };
  await waitFor(() => expect(button("Training starten").disabled).toBe(false));
  expect(calls("training_download_weights")).toEqual([{ trainer: "ace-step" }]);
  expect(screen.queryByRole("button", { name: /Gewichte/ })).toBeNull();
});

it("shows no error after the download of the weights was cancelled", async () => {
  check = { ...check, problems: ["training_weights_missing"], download_bytes: 3.2e9 };
  const answer = mocks.invoke.getMockImplementation();
  let abort = (_error: string) => {};
  // Tauri rejects with the plain text of an error.
  mocks.invoke.mockImplementation((command: string) => command === "training_download_weights"
    ? new Promise((_, reject) => { abort = reject; }) : answer?.(command));
  show();
  fireEvent.click(await screen.findByRole("button", { name: "Gewichte laden (3,2 GB)" }));
  fireEvent.click(await screen.findByRole("button", { name: "Download abbrechen" }));
  abort("Operation cancelled");
  expect(await screen.findByRole("button", { name: "Gewichte laden (3,2 GB)" })).toBeTruthy();
  expect(screen.queryByText(/Operation cancelled/)).toBeNull();
});

it("only checks weights that are already there", async () => {
  check = { ...check, problems: ["training_weights_missing"] };
  show();
  expect(await screen.findByRole("button", { name: "Prüfen" })).toBeTruthy();
  expect(button("Training starten").disabled).toBe(true);
});

it("explains problems and does not start with them", async () => {
  check = { ...check, problems: ["training_memory", "training_disk_space"], warnings: ["training_memory_warning"] };
  show();
  expect(await screen.findByText(/zu wenig Arbeitsspeicher/)).toBeTruthy();
  expect(screen.getByText(/zu wenig Platz/)).toBeTruthy();
  expect(screen.getByText(/Ausschnitte über 30 Sekunden/)).toBeTruthy();
  expect(button("Training starten").disabled).toBe(true);
});

it("says that a training waits for other jobs", async () => {
  queue = { running: [{ id: "song", caption: "jazz", message: null, kind: "song" }], queued: 0 };
  show();
  expect(await screen.findByText(/Das Training beginnt danach/)).toBeTruthy();
});

it("shows the three phases, the remaining time and the course of a running training", async () => {
  jobs = [job({ losses: [[50, 0.8], [100, 0.4]], checkpoints: [50, 100] })];
  const { client } = show();
  client.setQueryData(["generation-progress"], { job: { job_id: "job", phase: "training_train", sequence: 1, elapsed_seconds: 60,
    step: 120, total_steps: 250, overall_percent: 53, estimated_remaining_seconds: 3725 } });
  const card = within(await screen.findByRole("article"));
  expect(card.getByText("Läuft")).toBeTruthy();
  const bars = card.getAllByRole<HTMLProgressElement>("progressbar");
  expect(bars.map(bar => bar.getAttribute("aria-label"))).toEqual(["Vorbereiten", "Aufnahmen umrechnen", "Trainieren"]);
  expect(bars.map(bar => [bar.getAttribute("value"), bar.getAttribute("max")])).toEqual([["1", "1"], ["1", "1"], ["120", "250"]]);
  expect(card.getByText(/120 \/ 250 · .* ≈ 1:02:05/)).toBeTruthy();
  expect(card.getByRole("img", { name: "Verlust von 0,8 bei Schritt 50 bis 0,4 bei Schritt 100" })).toBeTruthy();
  expect(card.getByText(/sagt wenig über den Klang/)).toBeTruthy();
  expect(card.getByRole("button", { name: "Zwischenstand von Schritt 100 übernehmen" })).toBeTruthy();
  fireEvent.click(card.getByRole("button", { name: "Anhalten" }));
  await waitFor(() => expect(calls("training_stop")).toEqual([{ id: "job" }]));
});

it("shows how the test recordings fare and recommends the best step", async () => {
  jobs = [job({ status: "done", checkpoints: [50, 100, 150], held_out: [[0, 0.8], [50, 0.7], [100, 0.68], [150, 0.72]] })];
  show();
  const card = within(await screen.findByRole("article"));
  expect(card.getByText(/schnitt Schritt 100 besser ab als das Ergebnis/)).toBeTruthy();
  expect(card.getByRole("button", { name: "Ergebnis übernehmen" })).toBeTruthy();
  expect(card.getByRole("button", { name: "Empfohlen · Schritt 100 übernehmen" })).toBeTruthy();
  expect(card.getByRole("img", { name: /am niedrigsten -15,0\s%.* bei Schritt 100, zuletzt -10,0\s%.* bei Schritt 150/, hidden: true })).toBeTruthy();
  expect(card.getByText(/Schritt 150 · Testaufnahmen -10,0/)).toBeTruthy();
  expect(card.getByText(/Steigt sie, lernt es nur noch deine Aufnahmen auswendig/)).toBeTruthy();
});

it("recommends nothing else if the last step is about as good as any or nothing was measured", async () => {
  jobs = [
    job({ id: "a", status: "done", checkpoints: [50, 100], held_out: [[0, 0.8], [50, 0.7], [100, 0.6]] }),
    job({ id: "c", status: "done", checkpoints: [50, 100], held_out: [[0, 0.8], [50, 0.7], [100, 0.701]] }),
    job({ id: "b", status: "done", checkpoints: [50, 100] }),
  ];
  show();
  const cards = (await screen.findAllByRole("article")).map(card => within(card));
  for (const card of cards) expect(card.queryByText(/Empfohlen|besser ab/)).toBeNull();
  expect(cards[2].queryByText(/Testaufnahmen/)).toBeNull();
});

it("continues a stopped training with one button and asks before it starts over", async () => {
  jobs = [job({ status: "stopped", checkpoints: [120] })];
  mocks.confirm.mockResolvedValueOnce(false);
  show(false);
  fireEvent.click(await screen.findByRole("button", { name: "Fortsetzen" }));
  await waitFor(() => expect(calls("training_resume")).toEqual([{ id: "job" }]));
  await waitFor(() => expect(button("Von vorn beginnen").disabled).toBe(false));
  fireEvent.click(button("Von vorn beginnen"));
  await waitFor(() => expect(mocks.confirm).toHaveBeenCalledOnce());
  await waitFor(() => expect(button("Von vorn beginnen").disabled).toBe(false));
  expect(calls("training_restart")).toEqual([]);
  fireEvent.click(button("Von vorn beginnen"));
  await waitFor(() => expect(calls("training_restart")).toEqual([{ id: "job" }]));
});

it("names the clip of an error and offers to start over after a mismatch", async () => {
  jobs = [
    job({ id: "a", status: "failed", error: "training_error_audio_unreadable", error_clip: "Low Tide · 1:30" }),
    job({ id: "b", status: "failed", error: "training_error_checkpoint_mismatch" }),
  ];
  show();
  expect(await screen.findByText("Betroffen: Low Tide · 1:30")).toBeTruthy();
  const [unreadable, mismatch] = screen.getAllByRole("article").map(card => within(card));
  expect(unreadable.getByRole("button", { name: "Fortsetzen" })).toBeTruthy();
  expect(mismatch.queryByRole("button", { name: "Fortsetzen" })).toBeNull();
  expect(mismatch.getByRole("button", { name: "Von vorn beginnen" })).toBeTruthy();
});

it("sums up a finished training and deletes it after a confirmation", async () => {
  jobs = [job({ status: "done", seconds: 512, peak_memory_bytes: 5.5 * 1024 ** 3 })];
  show();
  expect(await screen.findByText("Schritte: 250 · Dauer: 8:32 · Arbeitsspeicher: bis 5,5 GB")).toBeTruthy();
  fireEvent.click(button("Training löschen"));
  await waitFor(() => expect(calls("training_delete_job")).toEqual([{ id: "job" }]));
  expect(mocks.confirm).toHaveBeenCalledOnce();
});
