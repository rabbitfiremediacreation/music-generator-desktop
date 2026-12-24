// @vitest-environment happy-dom
import { useState } from "react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { QueryClientProvider } from "@tanstack/react-query";
import { setLang } from "../i18n.js";
import type { Filter, Song } from "../types";
import { createAppQueryClient } from "./data";
import { EventBridge } from "./events";
import { GenerationAdmissionProvider } from "./generation/admission";
import { I18nProvider } from "./i18n";
import { Library } from "./library/Library";
import { PlayerProvider } from "./player";

const ipc = vi.hoisted(() => ({ listen: vi.fn(), invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: ipc.listen }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: ipc.invoke, convertFileSrc: (path: string) => path }));

const handlers = new Map<string, (event: { payload: unknown }) => void>();
let songs: Song[];
let holdPage: ((filter: Filter) => Promise<void> | undefined) | undefined;

function song(id: string, values: Partial<Song> = {}): Song {
  return {
    id, title: id, caption: "night", letter: null, group_id: id, status: "done", favorite: false, params: {},
    result_meta: null, created_at: "2026-01-01", lyrics: "", finished_at: null, message: null, seed: 1, file: null,
    audio_missing: false, folder_id: null, path: null, ...values,
  } as Song;
}

async function songPage(filter: Filter) {
  const matching = songs.filter(entry => (!filter.favorites || entry.favorite)
    && (!filter.folder || (entry.folder_id ?? "none") === filter.folder)
    && (!filter.q || entry.title?.includes(filter.q)));
  await holdPage?.(filter);
  return { songs: matching, total: matching.length };
}

beforeEach(() => {
  setLang("en");
  songs = [];
  holdPage = undefined;
  handlers.clear();
  ipc.listen.mockReset().mockImplementation(async (name, handler) => { handlers.set(name, handler); return () => {}; });
  ipc.invoke.mockReset().mockImplementation(async (name, args) => {
    if (name === "list_song_page") return songPage(args.filter);
    if (name === "list_folders") return {
      folders: [{ id: "ideas", name: "Ideas", count: songs.filter(entry => entry.folder_id === "ideas").length }],
      all: songs.length, none: songs.filter(entry => !entry.folder_id).length,
    };
    if (name === "queue") return { running: [], queued: 0, active: false, progress: null, library: { count: songs.length, bytes: 0 } };
    if (name === "get_settings") return { export_format: "wav" };
  });
});
afterEach(cleanup);

function mount() {
  function TestLibrary() {
    const [folder, setFolder] = useState("");
    return <Library folder={folder} onFolderChange={setFolder} onReuse={() => {}} selection={null}/>;
  }
  return render(<QueryClientProvider client={createAppQueryClient()}><I18nProvider><EventBridge>
    <GenerationAdmissionProvider><PlayerProvider><TestLibrary/></PlayerProvider></GenerationAdmissionProvider>
  </EventBridge></I18nProvider></QueryClientProvider>);
}

/** Stores a song the way a finished job does: first the row, then the event. */
function finish(entry: Song) {
  songs = [entry, ...songs];
  act(() => handlers.get("library-changed")!({ payload: null }));
}

const favoritesOnly = () => screen.getByRole("button", { name: "Show favorites only" });
const HIDDEN = "Search or the favorites filter hides all songs";

it("explains a finished song that search and favorites hide, and shows it once both are cleared", async () => {
  songs = [song("Old")];
  mount();
  const search = await screen.findByRole("searchbox");
  await userEvent.type(search, "zzz");
  await screen.findByText(HIDDEN);
  await userEvent.click(favoritesOnly());
  await screen.findByText(HIDDEN);
  finish(song("Remix"));
  await screen.findByRole("button", { name: "All 2" });
  expect(screen.queryByRole("article")).toBeNull();
  expect(screen.queryByText("Nothing yet")).toBeNull();

  const clear = screen.getByRole("button", { name: "Clear search and favorites filter" });
  while (document.activeElement !== clear) await userEvent.tab();
  await userEvent.keyboard("{Enter}");
  await screen.findByRole("article", { name: "Remix" });
  expect(search).toHaveProperty("value", "");
  expect(favoritesOnly().getAttribute("aria-pressed")).toBe("false");
  expect(document.activeElement).toBe(search);
});

it("keeps the plain text when there is nothing a filter could hide", async () => {
  mount();
  await userEvent.click(await screen.findByRole("button", { name: "Show favorites only" }));
  await screen.findByText("Nothing yet");
  expect(screen.queryByText(HIDDEN)).toBeNull();
});

it("does not blame the filter when the songs could not be read", async () => {
  songs = [song("Old")];
  mount();
  await screen.findByRole("article", { name: "Old" });
  holdPage = () => Promise.reject(new Error("database is locked"));
  await userEvent.click(favoritesOnly());
  await screen.findByRole("alert");
  expect(screen.queryByText(HIDDEN)).toBeNull();
});

it("blames the filter only in folders that hold songs", async () => {
  songs = [song("Old")];
  mount();
  await userEvent.click(await screen.findByRole("button", { name: "Ideas 0" }));
  await screen.findByText("Nothing yet");
  await userEvent.click(favoritesOnly());
  await screen.findByText("Nothing yet");
  await userEvent.click(screen.getByRole("button", { name: "Unsorted 1" }));
  await screen.findByText(HIDDEN);
});

it("shows a finished song without a filter as soon as the library changes", async () => {
  mount();
  await screen.findByText("Nothing yet");
  finish(song("Remix"));
  await screen.findByRole("article", { name: "Remix" });
});

it("shows a song that finished while the unfiltered page was still loading", async () => {
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  holdPage = () => held;
  mount();
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("list_song_page", expect.anything()));
  finish(song("Remix"));
  await new Promise(resolve => setTimeout(resolve, 150));
  release();
  await screen.findByRole("article", { name: "Remix" });
});

it("shows a song that finished while an abandoned page was still loading", async () => {
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  holdPage = filter => filter.favorites ? undefined : held;
  mount();
  await waitFor(() => expect(ipc.invoke).toHaveBeenCalledWith("list_song_page", expect.anything()));
  await userEvent.click(favoritesOnly());
  await screen.findByText("Nothing yet");
  finish(song("Remix"));
  await screen.findByRole("button", { name: "All 1" });
  await new Promise(resolve => setTimeout(resolve, 150));
  await act(async () => { release(); });
  await userEvent.click(favoritesOnly());
  await screen.findByRole("article", { name: "Remix" });
});
