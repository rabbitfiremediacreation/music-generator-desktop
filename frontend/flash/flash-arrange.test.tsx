// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import type { Song } from "../types";
import { FlashSongDetails } from "./FlashSongDetails";
import { flashRequest } from "./options";
import { flashSong, renderFlash } from "./test-support";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const score = "X:1\nK:C\n% verse\nCDEF|", arranged = "X:1\nK:C\n% chorus\nC4|";
const parts = [{ name: "intro", seconds: 10 }, { name: "verse", seconds: 30 }, { name: "chorus", seconds: 20.4 }];
const sung = (lyrics = "[Verse]\nWaves\n\n[Chorus]\nShore", patch: Partial<Song> = {}) => flashSong({
  lyrics, result_meta: { duration: 59, flash: { score, plan: { duration: 60 } } },
  params: { ...flashSong().params, style: "folk", lyrics, instrumental: false, seed: 7 }, ...patch,
});

async function open(song: Song, onReuse = vi.fn()) {
  renderFlash(<FlashSongDetails song={song} onReuse={onReuse} showVersions />);
  fireEvent.click(await screen.findByRole("radio", { name: "Songparts umstellen" }));
  return onReuse;
}
const order = () => within(screen.getByRole("list")).getAllByRole("listitem").map(item => item.querySelector("span")!.textContent);
const press = (name: string) => fireEvent.click(screen.getByRole("button", { name }));

beforeEach(() => {
  setLang("de"); mocks.invoke.mockReset();
  mocks.invoke.mockImplementation(async (name: string) => name === "flash_score_parts" ? parts : name === "flash_arrange_score" ? arranged : undefined);
});
afterEach(cleanup);

it("moves, repeats and removes sections and keeps the focus on the moved one", async () => {
  await open(sung());
  expect(order()).toEqual(["Intro", "Strophe", "Refrain"]);
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "Ins Formular übernehmen" }).disabled).toBe(true);
  press("Nach oben: Refrain, Position 3");
  expect(order()).toEqual(["Intro", "Refrain", "Strophe"]);
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Nach oben: Refrain, Position 2" }));
  expect(screen.getByRole("status").textContent).toBe("Refrain steht jetzt an Position 2 von 3.");
  press("Nach oben: Refrain, Position 2");
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Nach unten: Refrain, Position 1" }));
  press("Wiederholen: Refrain, Position 1");
  expect(order()).toEqual(["Refrain", "Refrain", "Intro", "Strophe"]);
  press("Entfernen: Strophe, Position 4");
  expect(order()).toEqual(["Refrain", "Refrain", "Intro"]);
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Entfernen: Intro, Position 3" }));
  press("Ursprüngliche Reihenfolge");
  expect(order()).toEqual(["Intro", "Strophe", "Refrain"]);
  for (const name of ["Intro, Position 1", "Strophe, Position 1"]) press(`Entfernen: ${name}`);
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "Entfernen: Refrain, Position 1" }).disabled).toBe(true);
});

it("fills the form with the new score, length and lyrics and starts nothing", async () => {
  const song = sung(), before = structuredClone(song), onReuse = await open(song);
  press("Wiederholen: Refrain, Position 3");
  expect(screen.getByText("Geplante Länge: etwa 1:20")).toBeTruthy();
  expect(screen.getByText(/Der ganze Song wird neu aufgenommen/)).toBeTruthy();
  expect(screen.getByText(/Der Liedtext folgt der neuen Reihenfolge/)).toBeTruthy();
  press("Ins Formular übernehmen");
  await waitFor(() => expect(onReuse).toHaveBeenCalledOnce());
  expect(mocks.invoke).toHaveBeenCalledWith("flash_arrange_score", { id: "song", order: [0, 1, 2, 2] });
  const version: Song = onReuse.mock.calls[0][0], lyrics = "[Verse]\nWaves\n\n[Chorus]\nShore\n\n[Chorus]\nShore";
  expect(version).toMatchObject({ title: "Harbour (Neuer Aufbau)", lyrics, params: { lyrics, duration: 80, seed: -1, style: "folk" } });
  expect(flashRequest(version.params.flash!, false)).toEqual({ score: arranged, source_song_id: "song" });
  expect(mocks.invoke).not.toHaveBeenCalledWith("generate", expect.anything());
  expect(song).toEqual(before);
});

it("says when the lyrics stay as they are", async () => {
  const onReuse = await open(sung("Words without sections"));
  expect(screen.queryByText(/nicht eindeutig/)).toBeNull();
  press("Entfernen: Intro, Position 1");
  expect(screen.getByText(/nicht eindeutig zuordnen und bleibt unverändert/)).toBeTruthy();
  press("Ins Formular übernehmen");
  await waitFor(() => expect(onReuse.mock.calls[0][0].params).toMatchObject({ lyrics: "Words without sections", duration: 50 }));
});

it("leaves the lyrics of instrumentals alone", async () => {
  await open(flashSong());
  press("Entfernen: Intro, Position 1");
  expect(screen.queryByText(/Liedtext/)).toBeNull();
});

it("stops at ten minutes", async () => {
  mocks.invoke.mockResolvedValue([{ name: "verse", seconds: 300 }, { name: "chorus", seconds: 290 }]);
  await open(sung(undefined, { result_meta: { flash: { score, plan: { duration: 590 } } } }));
  press("Wiederholen: Refrain, Position 2");
  expect(screen.getByRole("alert").textContent).toContain("länger als 10 Minuten");
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "Ins Formular übernehmen" }).disabled).toBe(true);
});

it("never plans less than the shortest song", async () => {
  mocks.invoke.mockResolvedValue([{ name: "verse", seconds: 2 }, { name: "chorus", seconds: 62 }]);
  await open(sung());
  press("Entfernen: Refrain, Position 2");
  expect(screen.getByText("Geplante Länge: etwa 0:05")).toBeTruthy();
});

it("leaves the form alone when the answer comes after the details were closed", async () => {
  let answer!: (score: string) => void;
  mocks.invoke.mockImplementation((name: string) => name === "flash_score_parts" ? Promise.resolve(parts) : new Promise(resolve => { answer = resolve; }));
  const onReuse = await open(sung());
  press("Entfernen: Intro, Position 1");
  press("Ins Formular übernehmen");
  await waitFor(() => expect(answer).toBeTypeOf("function"));
  cleanup();
  answer(arranged);
  await new Promise(resolve => setTimeout(resolve));
  expect(onReuse).not.toHaveBeenCalled();
});

it("explains a refused order and leaves the form alone", async () => {
  mocks.invoke.mockImplementation(async (name: string) => { if (name === "flash_score_parts") return parts; throw "flash_score_arrangement::"; });
  const onReuse = await open(sung());
  press("Entfernen: Intro, Position 1");
  press("Ins Formular übernehmen");
  expect((await screen.findByRole("alert")).textContent).toContain("gehaltener Ton");
  expect(onReuse).not.toHaveBeenCalled();
  press("Nach oben: Refrain, Position 2");
  expect(screen.queryByRole("alert")).toBeNull();
});

it("is offered only with a score and names an unreadable one when opened", async () => {
  const view = renderFlash(<FlashSongDetails showVersions song={flashSong({ result_meta: { flash: { score: null } } })} onReuse={() => {}} />);
  expect(screen.queryByRole("radio", { name: "Songparts umstellen" })).toBeNull();
  mocks.invoke.mockRejectedValue("flash_score_bar:4:");
  view.update(<FlashSongDetails showVersions={false} song={sung()} onReuse={() => {}} />);
  expect(mocks.invoke).not.toHaveBeenCalledWith("flash_score_parts", expect.anything());
  view.update(<FlashSongDetails showVersions song={sung()} onReuse={() => {}} />);
  expect(await screen.findByText(/Zeile 4/)).toBeTruthy();
  expect(screen.queryByRole("radio", { name: "Songparts umstellen" })).toBeNull();
});
