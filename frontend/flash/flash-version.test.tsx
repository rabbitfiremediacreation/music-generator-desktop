// @vitest-environment happy-dom
import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import { queryKeys } from "../react/data";
import type { Song } from "../types";
import { FlashFields } from "./FlashFields";
import { FlashOrigin, FlashVersionItems, FlashVersionNote } from "./FlashVersion";
import { flashRequest } from "./options";
import { flashSong, renderFlash } from "./test-support";
import { flashVersion } from "./versions";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

const score = "X:1\nK:C\nCDEF|";
const sung = (patch: Partial<Song> = {}) => flashSong({
  lyrics: "[Verse]\nOld words", result_meta: { duration: 41.2, flash: { score, plan: { duration: 42.5 } } },
  params: { ...flashSong().params, style: "folk", lyrics: "[Verse]\nOld words", instrumental: false, duration: 600, seed: 7, variants: 4,
    flash: { auto_duration: true, bpm: 90, language: "de", score: "K:D\nA|", score_semitones: 2, retake: { song_id: "older", seconds: 3 } } }, ...patch,
});
const labels = () => screen.queryAllByRole("menuitem").map(item => item.textContent);
beforeEach(() => { setLang("de"); mocks.invoke.mockReset(); });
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
  const onReuse = vi.fn(), close = vi.fn();
  renderFlash(<FlashVersionItems song={sung()} close={close} onReuse={onReuse} />);
  fireEvent.click(screen.getByRole("menuitem", { name: "Neuer Liedtext, gleiche Melodie" }));
  expect(onReuse).toHaveBeenCalledWith(expect.objectContaining({ title: "Harbour (Neuer Text)" }), "lyrics");
  expect(close).toHaveBeenCalled();
  expect(mocks.invoke).not.toHaveBeenCalledWith("generate", expect.anything());
});

it("offers only what the score of the song allows", () => {
  const view = renderFlash(<FlashVersionItems song={flashSong()} close={() => {}} onReuse={() => {}} />);
  expect(labels()).toEqual(["Über die Partitur remixen"]);
  const others = [sung({ result_meta: { flash: { score: null } } }), sung({ status: "running" }),
    sung({ params: { model_selection: { provider: "yue2", synthesis: "a", language: "" } } })];
  for (const song of others) {
    view.update(<FlashVersionItems song={song} close={() => {}} onReuse={() => {}} />);
    expect(labels()).toEqual([]);
  }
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
  renderFlash(<FlashFields options={{ score, score_semitones: 2, source_song_id: "song", bpm: 90 }} onChange={onChange} instrumental={false} />);
  fireEvent.change(document.querySelector("textarea[name=flash_score]")!, { target: { value: "" } });
  expect(flashRequest({ ...onChange.mock.calls[0][0], score }, false)).toEqual({ bpm: 90, score });
});

it("announces the new recording only while the form follows the score", async () => {
  mocks.invoke.mockResolvedValue(flashSong());
  const view = renderFlash(<FlashVersionNote options={{ score, source_song_id: "song" }} />);
  expect(screen.getByRole("status").textContent).toContain("auch die Begleitung ist neu");
  view.update(<FlashVersionNote options={{ source_song_id: "song" }} />);
  expect(screen.queryByRole("status")).toBeNull();
});
