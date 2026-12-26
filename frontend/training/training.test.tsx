// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../flash/test-support";
import { I18N, setLang } from "../i18n.js";
import { TrainingView } from "./TrainingView";
import type { Job } from "./jobs/types";
import type { Clip, Dataset, Recording } from "./types";

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), confirm: vi.fn(), fetch: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ confirm: mocks.confirm }));

const clip = (patch: Partial<Clip> = {}): Clip => ({ id: "clip", start: 0, end: 90, caption: "slow piano", lyrics: "", issues: [], ...patch });
const recording = (patch: Partial<Recording> = {}): Recording => ({
  id: "rain", name: "Rain", seconds: 90, usage_right: "own", split: "train", language: "", bpm: 0, key: "",
  trains_only: null, clips: [clip()], issues: [], ...patch,
});
let dataset: Dataset;
let fail: Record<string, string>;
let trainings: Job[];
const finishedTraining: Job = {
  id: "job", dataset_id: "set", trainer: "ace-step", trainer_name: "ACE-Step 1.5 SFT", status: "done", phase: "train", completed: 250, total: 250,
  options: { rank: 32, alpha: 64, steps: 250, learning_rate: 0.0001, batch_size: 1, seed: 42, checkpoint_every: 50 },
  error: null, error_clip: null, seconds: 512, peak_memory_bytes: null, created_at: "2026-12-25T10:00:00Z", finished_at: "2026-12-25T10:09:00Z",
  checkpoints: [], losses: [], held_out: [], samples: [], license: null,
};
const calls = (command: string) => mocks.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args);
const button = (name: string) => screen.getByRole<HTMLButtonElement>("button", { name });
const leave = (field: HTMLElement, value: string) => { fireEvent.change(field, { target: { value } }); fireEvent.blur(field); };

beforeEach(() => {
  setLang("de");
  fail = {};
  trainings = [];
  dataset = { id: "set", name: "Nachtlieder", trigger_word: "", recordings: [recording()], issues: [], ready: true };
  mocks.confirm.mockReset().mockResolvedValue(true);
  vi.stubGlobal("fetch", mocks.fetch.mockReset().mockResolvedValue(new Response("null")));
  mocks.invoke.mockReset().mockImplementation(async (command: string, args: { change?: object }) => {
    if (fail[command]) throw fail[command];
    switch (command) {
      case "training_datasets": return [{ id: "set", name: dataset.name, recordings: dataset.recordings.length, seconds: 90, ready: dataset.ready }];
      case "training_dataset": return structuredClone(dataset);
      case "training_jobs": return trainings;
      case "training_trainers": return [];
      case "training_create_dataset": return "set";
      case "training_update_recording": Object.assign(dataset.recordings[0], args.change); return null;
      case "training_update_clip": Object.assign(dataset.recordings[0].clips[0], args.change); return null;
      case "training_recording_audio": return { path: "/rain.wav", peaks: [0.5, 1] };
      case "training_pick": return [{ id: "a", name: "a.wav" }, { id: "b", name: "b.wav" }];
      case "list_song_page": return { songs: [flashSong()], total: 1 };
      default: return null;
    }
  });
});
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

async function openDataset() {
  const view = renderFlash(<TrainingView active />);
  fireEvent.click(await screen.findByRole("button", { name: "Nachtlieder" }));
  await screen.findByRole("heading", { name: "Rain" });
  return view;
}
async function openRecording() {
  const view = await openDataset();
  fireEvent.click(button("Bearbeiten"));
  await waitFor(() => expect(view.container.querySelector("audio")).not.toBeNull());
  return view.container.querySelector("audio")!;
}

it("lists datasets and opens a new one", async () => {
  renderFlash(<TrainingView active />);
  expect(await screen.findByText("Aufnahmen: 1 · 1:30")).toBeTruthy();
  expect(screen.getByText("Bereit zum Training")).toBeTruthy();
  expect(button("Datensatz anlegen").disabled).toBe(true);
  fireEvent.change(screen.getByLabelText("Name des Datensatzes"), { target: { value: "Neu" } });
  fireEvent.click(button("Datensatz anlegen"));
  await screen.findByRole("button", { name: "Alle Datensätze" });
  expect(calls("training_create_dataset")).toEqual([{ name: "Neu" }]);
});

it("does not promise that the trigger word controls the sound", async () => {
  await openDataset();
  expect(screen.getByText("Das Wort wird beim Training vor jede Beschreibung gesetzt.")).toBeTruthy();
});

it("waits for a deliberate choice of the usage right", async () => {
  dataset = { ...dataset, ready: false, recordings: [recording({ usage_right: null, issues: ["usage_right"] })] };
  await openDataset();
  const right = screen.getByLabelText<HTMLSelectElement>("Nutzungsrecht");
  expect(right.value).toBe("");
  expect(screen.getByText("Nutzungsrecht wählen")).toBeTruthy();
  expect(screen.getByText("Aufnahmen mit fehlenden Angaben: 1 von 1")).toBeTruthy();
  fireEvent.change(right, { target: { value: "public_domain" } });
  await waitFor(() => expect(right.value).toBe("public_domain"));
  expect(calls("training_update_recording")).toEqual([{ id: "rain", change: { usage_right: "public_domain" } }]);
});

it("lets the user move a recording to the listening test", async () => {
  await openDataset();
  expect(screen.getByText(/Ab 5 Aufnahmen/)).toBeTruthy();
  fireEvent.change(screen.getByLabelText("Verwendung"), { target: { value: "held_out" } });
  await waitFor(() => expect(calls("training_update_recording")).toEqual([{ id: "rain", change: { split: "held_out" } }]));
});

it("marks recordings that may only train Flash", async () => {
  dataset.recordings.push(recording({ id: "flash", name: "Harbour", trains_only: "ace-music-flash" }));
  await openDataset();
  const marked = screen.getByRole("listitem", { name: "Harbour" });
  expect(within(marked).getByText(/darf damit nur Flash trainiert werden/)).toBeTruthy();
  expect(within(screen.getByRole("listitem", { name: "Rain" })).queryByText(/nur Flash/)).toBeNull();
});

it("saves a description when the field is left and keeps it after an error", async () => {
  await openRecording();
  const field = screen.getByLabelText<HTMLTextAreaElement>("Beschreibung");
  fail.training_update_clip = "training_text_length";
  leave(field, "warm piano");
  expect(await screen.findByText(/Der Text ist zu lang/)).toBeTruthy();
  expect(field.value).toBe("warm piano");
  fail = {};
  fireEvent.blur(field);
  await waitFor(() => expect(screen.queryByText(/Der Text ist zu lang/)).toBeNull());
  expect(dataset.recordings[0].clips[0].caption).toBe("warm piano");
});

it("sets the borders of a clip from the player and by hand", async () => {
  const audio = await openRecording();
  audio.currentTime = 12.5;
  fireEvent.click(button("Anfang hier setzen"));
  await waitFor(() => expect(screen.getByLabelText<HTMLInputElement>("Anfang (s)").value).toBe("12.5"));
  leave(screen.getByLabelText("Ende (s)"), "400");
  await waitFor(() => expect(calls("training_update_clip")).toEqual([
    { id: "clip", change: { start: 12.5 } }, { id: "clip", change: { end: 90 } },
  ]));
});

it("stops a clip at its end and in a hidden area", async () => {
  dataset.recordings[0].clips = [clip({ start: 10, end: 20 })];
  const play = vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue();
  const pause = vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
  const audio = await openRecording();
  fireEvent.click(button("Ausschnitt anhören"));
  expect(audio.currentTime).toBe(10);
  expect(play).toHaveBeenCalledOnce();
  pause.mockClear();
  audio.currentTime = 19;
  fireEvent.timeUpdate(audio);
  expect(pause).not.toHaveBeenCalled();
  audio.currentTime = 20;
  fireEvent.timeUpdate(audio);
  expect(pause).toHaveBeenCalledOnce();
  vi.restoreAllMocks();
});

it("asks before a split drops the lyrics", async () => {
  dataset.recordings[0].clips = [clip({ lyrics: "Zug um Zug" })];
  mocks.confirm.mockResolvedValueOnce(false);
  await openRecording();
  fireEvent.click(button("In Abschnitte teilen"));
  await waitFor(() => expect(mocks.confirm).toHaveBeenCalledOnce());
  expect(calls("training_split_clip")).toEqual([]);
  await waitFor(() => expect(button("In Abschnitte teilen").disabled).toBe(false));
  fireEvent.click(button("In Abschnitte teilen"));
  await waitFor(() => expect(calls("training_split_clip")).toEqual([{ id: "clip", seconds: 30 }]));
});

it("imports chosen files one by one and names those that failed", async () => {
  await openDataset();
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (command: string, args: { file?: string }) => {
    if (command === "training_import_file" && args.file === "a") throw "training_duplicate";
    return invoke(command, args);
  });
  fireEvent.click(button("Dateien wählen …"));
  expect(await screen.findByText("a.wav: Diese Aufnahme ist schon im Datensatz.")).toBeTruthy();
  expect(calls("training_import_file")).toEqual([{ dataset: "set", file: "a" }, { dataset: "set", file: "b" }]);
});

it("stops after the current recording when the import is cancelled", async () => {
  let finish = () => {};
  await openDataset();
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation((command: string, args: object) =>
    command === "training_import_file" ? new Promise<void>(resolve => { finish = resolve; }) : invoke(command, args));
  fireEvent.click(button("Dateien wählen …"));
  expect(await screen.findByText("Aufnahme 1 von 2 wird hinzugefügt: a.wav")).toBeTruthy();
  expect(button("Datensatz löschen").disabled).toBe(true);
  fireEvent.click(button("Abbrechen"));
  finish();
  await waitFor(() => expect(button("Datensatz löschen").disabled).toBe(false));
  expect(calls("training_import_file")).toHaveLength(1);
});

it("adds songs of the library", async () => {
  await openDataset();
  fireEvent.click(button("Aus der Bibliothek …"));
  fireEvent.click(await screen.findByLabelText("Harbour A"));
  fireEvent.click(button("Hinzufügen (1)"));
  await waitFor(() => expect(calls("training_import_song")).toEqual([{ dataset: "set", song: "song" }]));
});

it("uploads dropped files and all recordings in dropped folders", async () => {
  await openDataset();
  const file = (name: string) => ({ isDirectory: false, name, file: (found: (file: File) => void) => found(new File(["x"], name)) });
  const portions = [[file("b.wav"), file("a.mp3"), file("cover.jpg"), file(".hidden.wav")], []];
  const folder = { isDirectory: true, name: "Album", createReader: () => ({ readEntries: (found: (entries: unknown[]) => void) => found(portions.shift()!) }) };
  const items = [
    { kind: "file", webkitGetAsEntry: () => folder, getAsFile: () => null },
    { kind: "file", webkitGetAsEntry: () => file("notes.txt"), getAsFile: () => new File(["x"], "notes.txt") },
  ];
  fireEvent.drop(screen.getByRole("region", { name: "Aufnahmen hinzufügen" }), { dataTransfer: { items } });
  await waitFor(() => expect(mocks.fetch.mock.calls.map(([url]) => new URLSearchParams(url.split("?")[1]).get("filename")))
    .toEqual(["a.mp3", "b.wav", "notes.txt"]));
});

it("deletes a dataset only after a confirmation", async () => {
  mocks.confirm.mockResolvedValueOnce(false);
  await openDataset();
  fireEvent.click(button("Datensatz löschen"));
  await waitFor(() => expect(mocks.confirm).toHaveBeenCalledOnce());
  expect(calls("training_delete_dataset")).toEqual([]);
  await waitFor(() => expect(button("Datensatz löschen").disabled).toBe(false));
  fireEvent.click(button("Datensatz löschen"));
  await screen.findByRole("button", { name: "Datensatz anlegen" });
  expect(calls("training_delete_dataset")).toEqual([{ id: "set" }]);
});

it("mentions the trainings that disappear with a dataset", async () => {
  trainings = [finishedTraining];
  await openDataset();
  await screen.findByRole("article");
  fireEvent.click(button("Datensatz löschen"));
  await waitFor(() => expect(mocks.confirm.mock.calls[0][0]).toContain("Auch seine Trainings (1)"));
});

it("shows a failed list with a way to try again", async () => {
  fail.training_datasets = "disk I/O error";
  renderFlash(<TrainingView active />);
  expect(await screen.findByText(/disk I\/O error/)).toBeTruthy();
  fail = {};
  fireEvent.click(button(I18N.de.retry as string));
  expect(await screen.findByRole("button", { name: "Nachtlieder" })).toBeTruthy();
});
