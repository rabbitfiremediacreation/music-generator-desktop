// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { flashSong, renderFlash } from "../flash/test-support";
import { setLang } from "../i18n.js";
import { SongDetails, type SongPane } from "../react/library/SongDetails";
import { SongRow } from "../react/library/SongRow";
import { catalogWithFlash, catalogWithNativeProfiles } from "../react/models/model-fixtures";
import type { ModelCatalog, Song } from "../types";
import { RerecordNote } from "./Rerecord";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const score = "X:1\nK:C\nCDEF|";
const yue2Profile = catalogWithNativeProfiles().profiles!.find(item => item.selection.provider === "yue2")!;
const yue2Song = (patch: Partial<Song> = {}) => flashSong({
  engine: "yue2", params: { model_selection: yue2Profile.selection, style: "lofi", instrumental: true },
  result_meta: { duration: 60, duration_source: "wav", abc: score }, ...patch,
});

/** A catalog for a Mac in which every YuE2 file is present and checked, or none is. */
function yue2Catalog(ready: boolean, patch: Partial<typeof yue2Profile> = {}): ModelCatalog {
  const catalog = catalogWithNativeProfiles();
  return {
    ...catalog, hardware: { ...catalog.hardware, platform: "macos", ram_bytes: 64 * 1024 ** 3 },
    models: catalog.models.map(model => ({ ...model, present: ready, verified: ready })),
    profiles: catalog.profiles!.map(item => ({ ...item, platforms: catalogWithFlash(null).profiles![0].platforms, available: true, engine_installed: true, unavailable_reason: null, ...patch })),
  };
}

const onReuse = vi.fn(), onModels = vi.fn(), onOpenEngines = vi.fn();
let scoreSeconds: () => number;
function show(song: Song, catalog: ModelCatalog, enabled = true, pane: SongPane = "rerecord") {
  mocks.invoke.mockImplementation(async (name: string) => name === "flash_score_seconds" ? scoreSeconds() :
    name === "get_settings" ? { labs_rerecord: enabled } : name === "model_catalog" ? catalog : name === "get_song" ? flashSong() : null);
  return renderFlash(<SongDetails song={song} pane={pane} onPane={() => {}} onReuse={onReuse} onMaster={() => {}} change={() => {}}
    onModels={onModels} onOpenEngines={onOpenEngines} />);
}
beforeEach(() => { setLang("de"); vi.clearAllMocks(); scoreSeconds = () => 117.7; });
afterEach(cleanup);

it("shows nothing while the feature is switched off", async () => {
  show(flashSong(), yue2Catalog(true), false);
  const called = (name: string) => mocks.invoke.mock.calls.some(([command]) => command === name);
  await waitFor(() => expect(called("get_settings")).toBe(true));
  await new Promise(resolve => setTimeout(resolve));
  expect(screen.queryByText(/neu aufnehmen/)).toBeNull();
  expect(called("model_catalog")).toBe(false);
});

it("fills the form for YuE2 only after a click and starts nothing", async () => {
  show(flashSong(), yue2Catalog(true));
  expect(await screen.findByRole("button", { name: "Mit YuE2 3B neu aufnehmen" })).toBeTruthy();
  expect(screen.getByText(/keine Umwandlung/)).toBeTruthy();
  const prepare = await screen.findByRole("button", { name: "Im Formular vorbereiten" });
  expect(onReuse).not.toHaveBeenCalled();
  fireEvent.click(prepare);
  const [song] = onReuse.mock.calls[0];
  expect(song.params).toMatchObject({ model_selection: { provider: "yue2" }, yue2: { abc: score, cot: "full", source_song_id: "song" } });
  expect(mocks.invoke).not.toHaveBeenCalledWith("generate", expect.anything());
});

it.each<[string, () => number, number]>([
  ["the length of its score", () => 117.7, 118],
  ["the length of its recording if the score cannot be read", () => { throw new Error("flash_score_empty::"); }, 60],
])("fills the form for Flash with the score of a YuE2 song and %s", async (_name, seconds, duration) => {
  const catalog = catalogWithFlash(null);
  scoreSeconds = seconds;
  show(yue2Song(), { ...catalog, models: catalog.models.map(model => ({ ...model, present: true, verified: true })) });
  fireEvent.click(await screen.findByRole("button", { name: "Im Formular vorbereiten" }));
  expect(mocks.invoke).toHaveBeenCalledWith("flash_score_seconds", { score });
  expect(onReuse.mock.calls[0][0].params).toMatchObject({ model_selection: { provider: "ace-music-flash" }, duration, flash: { score, source_song_id: "song" } });
});

it("checks the length of the score, not of the recording, against the limit of Flash", async () => {
  scoreSeconds = () => 601;
  show(yue2Song(), catalogWithFlash(null));
  expect(await screen.findByText("Der Song ist mit 10:01 zu lang für ACE Music v1 Flash. Möglich sind höchstens 10:00.")).toBeTruthy();
});

it("explains a score or a song that is too large instead of preparing it", async () => {
  const flash = { score, plan: { duration: 400 } };
  const view = show(flashSong({ result_meta: { flash } }), yue2Catalog(true));
  expect(await screen.findByText("Der Song ist mit 6:40 zu lang für YuE2 3B. Möglich sind höchstens 6:00.")).toBeTruthy();
  view.unmount();
  show(flashSong({ result_meta: { flash: { score: "C".repeat(20 * 1024) } } }), yue2Catalog(true));
  expect(await screen.findByText("Die Partitur ist mit 20 KiB zu groß für YuE2 3B. Möglich sind höchstens 16 KiB.")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Im Formular vorbereiten" })).toBeNull();
});

it("leads to the models or engines that are still missing", async () => {
  const view = show(flashSong(), yue2Catalog(false));
  fireEvent.click(await screen.findByRole("button", { name: "YuE2 3B einrichten" }));
  expect(onModels).toHaveBeenCalledWith(expect.objectContaining({ provider: "yue2" }));
  view.unmount();
  show(flashSong(), yue2Catalog(true, { available: false, engine_installed: false, unavailable_reason: "engine_install_required" }));
  fireEvent.click(await screen.findByRole("button", { name: "YuE2 3B einrichten" }));
  expect(onOpenEngines).toHaveBeenCalledOnce();
});

it("leads to the license of Flash without accepting it", async () => {
  show(yue2Song(), catalogWithFlash("flash_consent_required"));
  fireEvent.click(await screen.findByRole("button", { name: "ACE Music v1 Flash einrichten" }));
  expect(onModels).toHaveBeenCalledWith(expect.objectContaining({ provider: "ace-music-flash" }));
  expect(mocks.invoke.mock.calls.map(([name]) => name).filter(name => /accept|consent/.test(name))).toEqual([]);
});

it("offers no setup for a model this computer cannot run", async () => {
  const flash = catalogWithFlash(null);
  show(yue2Song(), { ...flash, hardware: { ...flash.hardware, platform: "windows" } });
  expect(await screen.findByText(/ACE Music v1 Flash ist auf diesem Computer nicht verfügbar/)).toBeTruthy();
  expect(screen.queryByRole("button", { name: /einrichten|vorbereiten/ })).toBeNull();
});

it("names the original of a YuE2 song and the model behind its score", async () => {
  mocks.invoke.mockImplementation(async (name: string) => name === "get_song" ? flashSong() : null);
  const origin = { engine: "ace-music-flash", model_selection: flashSong().params.model_selection };
  const params = { model_selection: yue2Profile.selection, yue2: { abc: score, source_song_id: "song" }, score_origin: origin };
  renderFlash(<><SongRow song={yue2Song({ params })} folders={[]} selection={null} armed={false} onArm={() => false} onDisarm={() => {}}
    onError={() => {}} newGroup={false} exportFormats={["wav"]} onReuse={() => {}} />
    <SongDetails song={yue2Song({ params })} pane={null} onPane={() => {}} onReuse={() => {}} onMaster={() => {}} change={() => {}} /></>);
  expect(await screen.findByText("Folgt der Partitur von „Harbour A“.")).toBeTruthy();
  const badges = within(screen.getByRole("group", { name: "Partitur" }));
  expect(badges.getByText("ACE Music v1 Flash Community License")).toBeTruthy();
  expect(badges.getByText("Nutzungsauflagen")).toBeTruthy();
});

it("announces the new recording only while the form follows the score", async () => {
  mocks.invoke.mockResolvedValue(flashSong());
  const view = renderFlash(<RerecordNote source="song" score={score} />);
  expect(screen.getByRole("status").textContent).toContain("Es entsteht eine neue Aufnahme, keine Umwandlung.");
  view.update(<RerecordNote source="song" score=" " />);
  expect(screen.queryByRole("status")).toBeNull();
});
