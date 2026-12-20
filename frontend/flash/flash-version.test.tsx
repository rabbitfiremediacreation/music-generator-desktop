// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import { queryKeys } from "../react/data";
import { invalidateModels } from "../react/models/model-state";
import type { Song } from "../types";
import { FlashFields } from "./FlashFields";
import { FlashOrigin, FlashVersionNote } from "./FlashVersion";
import { FlashVersionPicker } from "./FlashVersionPicker";
import { flashRequest } from "./options";
import { flashSong, renderFlash } from "./test-support";
import type { FlashContinuation } from "./types";
import { flashVersion } from "./versions";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const score = "X:1\nK:C\nCDEF|";
const sung = (patch: Partial<Song> = {}) => flashSong({
  lyrics: "[Verse]\nOld words", result_meta: { duration: 41.2, flash: { score, plan: { duration: 42.5 } } },
  params: { ...flashSong().params, style: "folk", lyrics: "[Verse]\nOld words", instrumental: false, duration: 600, seed: 7, variants: 4,
    flash: { auto_duration: true, bpm: 90, language: "de", score: "K:D\nA|", score_semitones: 2, retake: { song_id: "older", seconds: 3 } } }, ...patch,
});
const labels = () => screen.queryAllByRole("radio").map(item => item.closest("label")!.textContent);
beforeEach(() => { setLang("de"); mocks.invoke.mockReset().mockResolvedValue({ retake: true, extend: false }); });
afterEach(cleanup);

it("starts both versions from the same score, length and link", () => {
  const song = sung(), before = structuredClone(song);
  const remix = flashVersion(song, "style", "de"), lyrics = flashVersion(song, "lyrics", "de");
  expect(remix.title).toBe("Harbour (Remix)");
  expect(remix.params).toMatchObject({ style: "folk", lyrics: "[Verse]\nOld words", duration: 43, seed: -1, variants: 1 });
  expect(flashRequest(remix.params.flash!, false)).toEqual({ bpm: 90, language: "de", score, source_song_id: "song" });
  expect(lyrics.title).toBe("Harbour (Neuer Text)");
  expect(lyrics.params).toEqual({ ...remix.params, flash: { ...remix.params.flash, language: undefined } });
  expect(song).toEqual(before);
});

it("drops the link together with the score", () => {
  expect(flashRequest({ score: " ", source_song_id: "song" }, false)).toBeUndefined();
});

it("hands the prepared form and its first field to the caller", () => {
  const onReuse = vi.fn();
  renderFlash(<FlashVersionPicker song={sung()} parts={[]} onReuse={onReuse} />);
  expect(labels()).toEqual(["Anderer Stil", "Neuer Liedtext"]);
  fireEvent.click(screen.getByRole("radio", { name: "Neuer Liedtext" }));
  expect(onReuse).not.toHaveBeenCalled();
  fireEvent.click(screen.getByRole("button", { name: "Liedtext im Formular ändern" }));
  expect(onReuse).toHaveBeenCalledWith(expect.objectContaining({ title: "Harbour (Neuer Text)" }), "lyrics");
  expect(mocks.invoke).not.toHaveBeenCalledWith("generate", expect.anything());
});

it("offers only what the score of the song allows", async () => {
  const view = renderFlash(<FlashVersionPicker song={flashSong()} parts={[]} onReuse={() => {}} />);
  await waitFor(() => expect(labels()).toEqual(["Anderer Stil", "Ab einer Stelle neu"]));
  const others = [sung({ result_meta: { flash: { score: null } } }), sung({ status: "running" }),
    sung({ params: { model_selection: { provider: "yue2", synthesis: "a", language: "" } } })];
  for (const song of others) {
    view.update(<FlashVersionPicker song={song} parts={[]} onReuse={() => {}} />);
    expect(labels()).toEqual([]);
  }
});

it("continues a song only while its intermediate results exist", async () => {
  let answer = (_: FlashContinuation) => {};
  mocks.invoke.mockImplementation(() => new Promise<FlashContinuation>(resolve => { answer = resolve; }));
  const { client } = renderFlash(<FlashVersionPicker song={flashSong()} parts={[]} onReuse={() => {}} />);
  expect(labels()).toEqual(["Anderer Stil"]);
  expect(screen.getByText("Ab einer Stelle neu")).toBeTruthy();
  await act(async () => answer({ retake: true, extend: false }));
  await waitFor(() => expect(labels()).toEqual(["Anderer Stil", "Ab einer Stelle neu"]));
  act(() => { void invalidateModels(client); });
  await act(async () => answer({ retake: false, extend: false }));
  await waitFor(() => expect(screen.queryByText("Ab einer Stelle neu")).toBeNull());
  expect(labels()).toEqual(["Anderer Stil"]);
});

it("never offers a continuation from an outdated or failed answer", async () => {
  const picker = <FlashVersionPicker song={flashSong()} parts={[]} onReuse={() => {}} />;
  const answer = (continuation: () => Promise<FlashContinuation>) =>
    mocks.invoke.mockImplementation(async (name: string) => name === "flash_continuation" ? continuation() : []);
  answer(async () => ({ retake: true, extend: false }));
  const { client, update } = renderFlash(picker);
  const offered = ["Anderer Stil", "Ab einer Stelle neu"];
  await waitFor(() => expect(labels()).toEqual(offered));
  update(null);
  await act(() => new Promise(resolve => setTimeout(resolve)));
  let resolve = (_: FlashContinuation) => {};
  answer(() => new Promise(done => { resolve = done; }));
  update(picker);
  expect(labels()).toEqual(["Anderer Stil"]);
  await act(async () => resolve({ retake: true, extend: false }));
  await waitFor(() => expect(labels()).toEqual(offered));
  answer(async () => { throw new Error("offline"); });
  await act(() => invalidateModels(client));
  await waitFor(() => expect(labels()).toEqual(["Anderer Stil"]));
});

it("says why a song without score and intermediate results has no new version", async () => {
  mocks.invoke.mockResolvedValue({ retake: false, extend: false });
  const song = flashSong({ result_meta: { duration: 9, duration_source: "wav", flash: { session_id: "abc", score: null, draft: true } } });
  renderFlash(<FlashVersionPicker song={song} parts={[]} onReuse={() => {}} />);
  expect(await screen.findByText(/lässt sich hier nicht fortsetzen/)).toBeTruthy();
  expect(labels()).toEqual([]);
});

it("names the original and stays readable after it was deleted", async () => {
  mocks.invoke.mockImplementation(async (_: string, { id }: { id: string }) => {
    if (id === "song") return flashSong();
    throw new Error("Song not found");
  });
  const view = renderFlash(<FlashOrigin options={{ source_song_id: "song" }} />);
  expect(await screen.findByText("Neue Fassung von „Harbour A“")).toBeTruthy();
  view.update(<FlashOrigin options={{ source_song_id: "gone" }} />);
  expect(await screen.findByText("Neue Fassung eines Songs, der nicht mehr in der Bibliothek ist")).toBeTruthy();
});

it("notices that the original was deleted while its name is shown", async () => {
  mocks.invoke.mockResolvedValueOnce(flashSong()).mockRejectedValue(new Error("Song not found"));
  const view = renderFlash(<FlashOrigin options={{ source_song_id: "song" }} />);
  await screen.findByText("Neue Fassung von „Harbour A“");
  await act(() => view.client.invalidateQueries({ queryKey: queryKeys.song("song") }));
  expect(await screen.findByText(/nicht mehr in der Bibliothek/)).toBeTruthy();
});

it("forgets the original once the score was cleared by hand", () => {
  const onChange = vi.fn();
  const view = renderFlash(<FlashFields options={{ score, score_semitones: 2, source_song_id: "song", bpm: 90 }} onChange={onChange} instrumental={false} />);
  const field = document.querySelector("textarea[name=flash_score]")!;
  fireEvent.change(field, { target: { value: "K:C\nD4|" } });
  expect(onChange.mock.calls[0][0]).toMatchObject({ score: "K:C\nD4|", source_song_id: "song" });
  fireEvent.change(field, { target: { value: "" } });
  const cleared = onChange.mock.calls[1][0];
  view.update(<FlashFields options={cleared} onChange={onChange} instrumental={false} />);
  screen.getByRole("button", { name: "ABC-Datei importieren" }).focus();
  expect(field.closest("details")?.open).toBe(true);
  expect(flashRequest({ ...cleared, score }, false)).toEqual({ bpm: 90, score });
});

it("announces the new recording only while the form follows the score", async () => {
  mocks.invoke.mockResolvedValue(flashSong());
  const view = renderFlash(<FlashVersionNote options={{ score, source_song_id: "song" }} />);
  expect(screen.getByRole("status").textContent).toContain("auch die Begleitung ist neu");
  view.update(<FlashVersionNote options={{ source_song_id: "song" }} />);
  expect(screen.queryByRole("status")).toBeNull();
});
