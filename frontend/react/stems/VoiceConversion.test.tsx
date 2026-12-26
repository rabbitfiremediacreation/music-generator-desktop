// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { I18N, LANGS, setLang, t } from "../../i18n.js";
import type { StemJob, StemVoices } from "../../stems";
import "../i18n";
import { StemMixer } from "./StemMixer";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({
  invoke,
  convertFileSrc: (path: string) => path,
  Channel: class { constructor(readonly onmessage: (message: unknown) => void) {} },
}));
beforeEach(() => setLang("en"));
afterEach(cleanup);

const job: StemJob = {
  id: "project", status: "done", phase: "done", error: null, created_at: "", finished_at: "",
  project: { rate: 44100, channels: 2, frames: 44100, source_start_frame: 0, source_frames: 44100,
    roles: ["drums", "vocals"], engine: "Demucs", engine_version: "4.0.1", backend: "cpu", original_peak: .5, track_peaks: [] },
  request: { source_id: "source", pin: { model: "htdemucs", repository: "test", revision: "rev" }, start: 0, end: null,
    name: "Song", quality: "standard", overlap: .25, outputs: [], preview: false },
  source: { id: "source", song_id: null, name: "Song", hash: "hash", audio: { rate: 44100, channels: 2, frames: 44100, peaks: [] } },
};
const zoe = { id: "zoe", name: "Zoe", kind: "rvc" } as const, max = { id: "max", name: "Max", kind: "rvc" } as const;
const rvc = { installed: true, installing: false, bytes: 370_469_240 };
const recording = { installed: true, installing: false, bytes: 1_593_903_776 };

/** Open the mixer with the given state of the voice library. Commands in `handlers` replace the defaults. */
function mount(voices: Partial<StemVoices> = {}, handlers: Record<string, (args: never) => unknown> = {}, labs = true) {
  const library: StemVoices = {
    supported: true, engine_ready: true, models: { recording, rvc }, voices: [zoe, max], ...voices,
  };
  invoke.mockReset();
  invoke.mockImplementation(async (name: string, args: never) => {
    if (handlers[name]) return handlers[name](args);
    if (name === "stem_mixes" || name === "stem_exports") return [];
    if (name === "get_settings") return { export_formats: ["wav"], labs_voices: labs };
    if (name === "stem_voices") return { ...library, voices: [...library.voices] };
  });
  render(<QueryClientProvider client={new QueryClient()}>
    <StemMixer job={job} onBack={vi.fn()} onClose={vi.fn()} />
  </QueryClientProvider>);
  return library;
}

async function openDialog() {
  const title = t("stem_voice_change");
  fireEvent.click(await screen.findByRole("button", { name: title }));
  return within(await screen.findByRole("dialog", { name: title }));
}

it.each([["the switch is off", {}, false], ["the platform cannot change voices", { supported: false }, true]] as const)(
  "offers no voice change while %s", async (_reason, voices, labs) => {
    mount(voices, {}, labs);
    await screen.findByRole("button", { name: t("stem_layer_generate") });
    await act(async () => {});
    expect(screen.queryByRole("button", { name: t("stem_voice_change") })).toBeNull();
  });

it("turns the same vocal track into one new track per voice and keeps the original", async () => {
  mount({}, {
    stem_voice_convert: ({ request }: { request: { voice: string } }) =>
      ({ role: `layer_${request.voice}`, name: request.voice === "zoe" ? "Zoe +2" : "Max" }),
  });
  let dialog = await openDialog();
  expect(dialog.getByRole("note").textContent).toMatch(/^Experimental/);
  fireEvent.change(await dialog.findByLabelText(t("stem_voice_semitones")), { target: { value: "2" } });
  fireEvent.click(dialog.getByRole("button", { name: t("stem_voice_start") }));
  await screen.findByRole("region", { name: /Zoe \+2/ });
  expect(invoke).toHaveBeenCalledWith("stem_voice_convert", expect.objectContaining({
    id: "project", request: { voice: "zoe", source: "vocals", semitones: 2 },
  }));
  expect(screen.getByRole("button", { name: "Vocals · MUTE" }).getAttribute("aria-pressed")).toBe("true");

  dialog = await openDialog();
  fireEvent.change(dialog.getByLabelText(t("stem_voice_select")), { target: { value: "max" } });
  fireEvent.click(dialog.getByRole("button", { name: t("stem_voice_start") }));
  await screen.findByRole("region", { name: /Max/ });
  expect(screen.getByRole("region", { name: /Zoe \+2/ })).toBeTruthy();
  expect(screen.getByRole("region", { name: / Vocals$/ })).toBeTruthy();
});

it("shows progress in the mixer and cancels the running conversion", async () => {
  let fail!: (reason: string) => void;
  mount({}, {
    stem_voice_convert: ({ progress }: { progress: { onmessage: (update: unknown) => void } }) => new Promise((_, reject) => {
      fail = reject;
      progress.onmessage({ job_id: "live", phase: "converting", step: null, total_steps: null, overall_percent: 20 });
    }),
  });
  const dialog = await openDialog();
  fireEvent.click(dialog.getByRole("button", { name: t("stem_voice_start") }));
  await waitFor(() => expect(screen.getByRole("progressbar", { name: t("stem_layer_progress") }).getAttribute("value")).toBe("20"));
  fireEvent.click(screen.getByRole("button", { name: t("cancel") }));
  expect(invoke).toHaveBeenCalledWith("stem_cancel_track_generation", { id: "live" });
  await act(async () => fail("Operation cancelled"));
  expect(await screen.findByRole("button", { name: t("stem_voice_change") })).toBeTruthy();
  expect(screen.queryByText("Operation cancelled")).toBeNull();
});

it("opens the file dialog only after the statement that the voice may be used", async () => {
  const library = mount({ voices: [] }, {
    stem_voice_import: () => { library.voices.push(zoe); return zoe; },
  });
  const dialog = await openDialog();
  const pick = await dialog.findByRole<HTMLButtonElement>("button", { name: t("stem_voice_pick") });
  expect(dialog.getByRole<HTMLButtonElement>("button", { name: t("stem_voice_start") }).disabled).toBe(true);
  expect(pick.disabled).toBe(true);
  fireEvent.change(dialog.getByLabelText(t("stem_voice_name_field")), { target: { value: " Zoe " } });
  fireEvent.click(dialog.getByRole("checkbox"));
  fireEvent.click(pick);
  expect(await dialog.findByRole("option", { name: "Zoe" })).toBeTruthy();
  expect(invoke).toHaveBeenCalledWith("stem_voice_import", { title: t("stem_voice_add"), request: { name: "Zoe", confirmed: true } });
  await waitFor(() => expect(dialog.getByRole<HTMLInputElement>("checkbox").checked).toBe(false));
});

it("explains why a file was refused", async () => {
  mount({}, { stem_voice_import: () => { throw "stem_voice_checkpoint"; } });
  const dialog = await openDialog();
  fireEvent.click(dialog.getByRole("checkbox", { hidden: true }));
  fireEvent.click(dialog.getByRole("button", { name: t("stem_voice_pick"), hidden: true }));
  expect((await dialog.findByRole("alert")).textContent).toBe(t("stem_voice_checkpoint"));
});

it("removes a voice from the app", async () => {
  const library = mount({}, { stem_voice_remove: () => { library.voices.shift(); } });
  const dialog = await openDialog();
  fireEvent.click(await dialog.findByRole("button", { name: t("stem_voice_remove") }));
  await waitFor(() => expect(dialog.queryByRole("option", { name: "Zoe" })).toBeNull());
  expect(invoke).toHaveBeenCalledWith("stem_voice_remove", { id: "zoe" });
});

it("loads the base models before the first conversion with a trained voice", async () => {
  const library = mount({ models: { recording, rvc: { ...rvc, installed: false } } }, {
    stem_voice_install_model: () => { library.models.rvc.installed = true; },
  });
  const dialog = await openDialog();
  const start = dialog.getByRole<HTMLButtonElement>("button", { name: t("stem_voice_start") });
  const load = await dialog.findByRole("button", { name: `${t("picker_download")} (353 MiB)` });
  expect(start.disabled).toBe(true);
  expect(dialog.queryByText(t("stem_voice_singer_origin"))).toBeNull();
  fireEvent.click(load);
  await waitFor(() => expect(start.disabled).toBe(false));
  expect(invoke).toHaveBeenCalledWith("stem_voice_install_model", { kind: "rvc" });
  expect(dialog.queryByRole("button", { name: /353 MiB/ })).toBeNull();
});

it("states the unknown origin of the training data before the model for recordings is loaded", async () => {
  const library = mount({ models: { recording: { ...recording, installed: false }, rvc }, voices: [{ ...zoe, kind: "recording" }, max] }, {
    stem_voice_install_model: () => { library.models.recording.installed = true; },
  });
  const dialog = await openDialog();
  const load = await dialog.findByRole("button", { name: `${t("picker_download")} (1,520 MiB)` });
  const origin = dialog.getByText(t("stem_voice_singer_origin"));
  expect(origin.compareDocumentPosition(load) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  fireEvent.change(dialog.getByLabelText(t("stem_voice_select")), { target: { value: "max" } });
  expect(dialog.queryByRole("button", { name: /MiB/ })).toBeNull();
  fireEvent.change(dialog.getByLabelText(t("stem_voice_select")), { target: { value: "zoe" } });
  fireEvent.click(dialog.getByRole("button", { name: /1,520 MiB/ }));
  await waitFor(() => expect(dialog.queryByRole("button", { name: /MiB/ })).toBeNull());
  expect(invoke).toHaveBeenCalledWith("stem_voice_install_model", { kind: "recording" });
});

it("cancels the download that is running, whichever voice is chosen", async () => {
  mount({ models: { recording: { ...recording, installed: false, installing: true }, rvc: { ...rvc, installed: false } } });
  const dialog = await openDialog();
  fireEvent.click(await dialog.findByRole("button", { name: t("cancel") }));
  expect(invoke).toHaveBeenCalledWith("stem_pause_transfer", { id: "soulx-singer" });
});

it("asks for the current engine when the installed one cannot change voices", async () => {
  mount({ engine_ready: false });
  const dialog = await openDialog();
  expect(await dialog.findByText(t("stem_voice_engine"))).toBeTruthy();
  expect(dialog.getByRole<HTMLButtonElement>("button", { name: t("stem_voice_start") }).disabled).toBe(true);
});

it("has every text in all languages", () => {
  const texts = I18N as Record<string, Record<string, unknown>>;
  const keys = Object.keys(texts.de).filter(key => /^(stem_voice|labs_voices)/.test(key));
  expect(keys.length).toBeGreaterThan(25);
  for (const language of Object.keys(LANGS)) for (const key of keys) expect(texts[language][key], `${language}:${key}`).toBeTruthy();
});
