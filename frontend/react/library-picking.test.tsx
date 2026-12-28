// @vitest-environment happy-dom
import { useState } from "react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { setLang } from "../i18n.js";
import type { Song } from "../types";
import { createAppQueryClient } from "./data";
import { GenerationAdmissionProvider } from "./generation/admission";
import { I18nProvider } from "./i18n";
import { Library } from "./library/Library";
import { PlayerProvider } from "./player";

const ipc = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: ipc.invoke, convertFileSrc: (path: string) => path }));

let songs: Song[];
let refused: Record<string, string>;

function song(id: string, values: Partial<Song> = {}): Song {
  return {
    id, title: id, caption: "night", letter: null, group_id: id, status: "done", favorite: false, params: {},
    result_meta: null, created_at: "2026-01-01", lyrics: "", finished_at: null, message: null, seed: 1, file: null,
    audio_missing: false, folder_id: null, path: null, ...values,
  } as Song;
}

beforeEach(() => {
  setLang("en");
  songs = [song("Alpha"), song("Beta", { favorite: true }), song("Gamma", { folder_id: "ideas" })];
  refused = {};
  ipc.invoke.mockReset().mockImplementation(async (name, args) => {
    if (name === "list_song_page") {
      const { filter, offset, limit } = args;
      const matching = songs.filter(entry => (!filter.favorites || entry.favorite)
        && (!filter.folder || (entry.folder_id ?? "none") === filter.folder)
        && (!filter.q || entry.title?.includes(filter.q)));
      return { songs: matching.slice(offset, offset + limit), total: matching.length };
    }
    if (name === "list_folders") {
      const count = songs.filter(entry => entry.folder_id === "ideas").length;
      return { folders: [{ id: "ideas", name: "Ideas", count }], all: songs.length, none: songs.length - count };
    }
    if (name === "queue") return { running: [], queued: 0, active: false, progress: null, library: { count: songs.length, bytes: 0 } };
    if (name === "get_settings") return { export_format: "wav" };
    if (name === "delete_song") {
      if (refused[args.id]) throw refused[args.id];
      songs = songs.filter(entry => entry.id !== args.id);
    }
  });
});
afterEach(cleanup);

function mount() {
  const client = createAppQueryClient();
  function TestLibrary() {
    const [folder, setFolder] = useState("");
    return <Library folder={folder} onFolderChange={setFolder} onReuse={() => {}} selection={null}/>;
  }
  render(<QueryClientProvider client={client}><I18nProvider><GenerationAdmissionProvider><PlayerProvider>
    <TestLibrary/>
  </PlayerProvider></GenerationAdmissionProvider></I18nProvider></QueryClientProvider>);
  return client;
}

const press = (name: string) => fireEvent.click(screen.getByRole("button", { name }));
const box = (name: string) => screen.findByRole("checkbox", { name });
const bar = () => screen.queryByRole("group", { name: "Select several songs" });
const deleted = () => ipc.invoke.mock.calls.filter(([name]) => name === "delete_song").map(([, args]) => args.id);

/** Open the selection mode and tick the given songs. */
async function pick(...names: string[]) {
  fireEvent.click(await screen.findByRole("button", { name: "Select several songs" }));
  for (const name of names) fireEvent.click(await box(name));
}

/** Answer the only confirmation. */
function confirm(title: string, action: string) {
  fireEvent.click(within(screen.getByRole("dialog", { name: title })).getByRole("button", { name: action }));
}

it("looks as before until the selection mode is started, and leaves it with Escape", async () => {
  mount();
  await screen.findByRole("article", { name: "Alpha" });
  expect(screen.queryByRole("checkbox")).toBeNull();
  expect(bar()).toBeNull();
  await pick("Alpha");
  expect(within(bar()!).getByText("1 selected")).toBeTruthy();
  fireEvent.keyDown(screen.getByRole("searchbox"), { key: "Escape" });
  expect(bar()).not.toBeNull();
  fireEvent.keyDown(await box("Alpha"), { key: "Escape" });
  expect(bar()).toBeNull();
  expect(screen.queryByRole("checkbox")).toBeNull();
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Select several songs" }));
  await pick();
  expect(within(bar()!).getByText("0 selected")).toBeTruthy();
});

it("deletes only the selected songs after one confirmation that names them", async () => {
  mount();
  await pick("Alpha", "Gamma");
  press("Delete 2 songs");
  const dialog = within(screen.getByRole("dialog", { name: "Move 2 songs to the trash?" }));
  expect(dialog.getByText(/restore them/)).toBeTruthy();
  expect(dialog.getAllByRole("listitem").map(item => item.textContent)).toEqual(["Alpha", "Gamma"]);
  expect(document.activeElement).toBe(dialog.getByRole("button", { name: "Cancel" }));
  expect(deleted()).toEqual([]);
  confirm("Move 2 songs to the trash?", "Delete 2 songs");
  await screen.findByText("2 songs moved to the trash.");
  expect(deleted()).toEqual(["Alpha", "Gamma"]);
  expect(songs.map(entry => entry.id)).toEqual(["Beta"]);
  expect(screen.queryByRole("article", { name: "Alpha" })).toBeNull();
  expect(within(bar()!).getByText("0 selected")).toBeTruthy();
  expect(document.activeElement).toBe(bar());
});

it("deletes nothing when the confirmation is cancelled and keeps the selection", async () => {
  mount();
  await pick("Alpha", "Beta");
  press("Delete 2 songs");
  confirm("Move 2 songs to the trash?", "Cancel");
  expect(screen.queryByRole("dialog", { name: /Permanently/ })).toBeNull();
  expect(deleted()).toEqual([]);
  expect(await box("Alpha")).toHaveProperty("checked", true);
  expect(within(bar()!).getByText("2 selected")).toBeTruthy();
});

it("continues after a refused song, names it with the reason and keeps it selected", async () => {
  refused = { Alpha: "Cancel the song before deleting it", Beta: "permission denied" };
  mount();
  await pick();
  press("All on this page");
  press("Delete 3 songs");
  confirm("Move 3 songs to the trash?", "Delete 3 songs");
  const report = await screen.findByRole("alert");
  expect(deleted()).toEqual(["Alpha", "Beta", "Gamma"]);
  expect(screen.getByText("1 song moved to the trash.")).toBeTruthy();
  expect(within(report).getByText("2 songs were not deleted:")).toBeTruthy();
  expect(within(report).getAllByRole("listitem").map(item => item.textContent)).toEqual([
    "Alpha: The song or one of its versions is still in progress. Cancel that first.", "Beta: permission denied",
  ]);
  expect(await box("Alpha")).toHaveProperty("checked", true);
  expect(await box("Beta")).toHaveProperty("checked", true);
  expect(within(bar()!).getByText("2 selected")).toBeTruthy();
});

it("starts with an empty selection after every change of page, folder, search or filter", { timeout: 15_000 }, async () => {
  songs = Array.from({ length: 60 }, (_, index) => song(`Song ${index}`, { favorite: index === 0, folder_id: index === 0 ? "ideas" : null }));
  mount();
  await pick();
  const changes = [
    { change: () => press("Next"), shown: "Song 50" },
    { change: () => press("Previous"), shown: "Song 0" },
    { change: () => press("Ideas 1"), shown: "Song 0" },
    { change: () => press("All 60"), shown: "Song 1" },
    { change: () => press("Show favorites only"), shown: "Song 0" },
    { change: () => press("Show favorites only"), shown: "Song 1" },
    { change: () => fireEvent.change(screen.getByRole("searchbox"), { target: { value: "Song 0" } }), shown: "Song 0" },
  ];
  for (const { change, shown } of changes) {
    await waitFor(() => expect(screen.getByRole("button", { name: "All on this page" })).toHaveProperty("disabled", false));
    press("All on this page");
    expect(within(bar()!).queryByText("0 selected")).toBeNull();
    change();
    await within(bar()!).findByText("0 selected");
    expect(await box(shown)).toHaveProperty("checked", false);
    expect(screen.getByRole("button", { name: "Delete 0 songs" })).toHaveProperty("disabled", true);
  }
});

it("does not count or delete a selected song that left the shown page", async () => {
  songs = Array.from({ length: 50 }, (_, index) => song(`Song ${index}`));
  const client = mount();
  await pick("Song 48", "Song 49");
  songs = [song("New"), ...songs];
  await client.invalidateQueries({ queryKey: ["songs"] });
  await within(bar()!).findByText("1 selected");
  press("Delete 1 song");
  confirm("Move 1 song to the trash?", "Delete 1 song");
  await screen.findByText("1 song moved to the trash.");
  expect(deleted()).toEqual(["Song 48"]);
});

it("does not offer queued and running songs, like the menu of a single song", async () => {
  songs = [song("Waiting", { status: "queued" }), song("Running", { status: "running" }), song("Failed", { status: "error" })];
  mount();
  await pick();
  expect(await box("Waiting")).toHaveProperty("disabled", true);
  expect(await box("Running")).toHaveProperty("disabled", true);
  press("All on this page");
  press("Delete 1 song");
  confirm("Move 1 song to the trash?", "Delete 1 song");
  await screen.findByText("1 song moved to the trash.");
  expect(deleted()).toEqual(["Failed"]);
});

it("selects a song with a click on its row instead of opening it", async () => {
  mount();
  await pick();
  const row = screen.getByRole("article", { name: "Alpha" });
  fireEvent.click(row);
  expect(await box("Alpha")).toHaveProperty("checked", true);
  expect(within(row).getByRole("button", { name: "Alpha" }).getAttribute("aria-expanded")).toBe("false");
  fireEvent.click(row);
  expect(await box("Alpha")).toHaveProperty("checked", false);
});

it("still deletes a single song from its menu during the selection mode", async () => {
  mount();
  await pick("Alpha");
  fireEvent.click(within(screen.getByRole("article", { name: "Beta" })).getByRole("button", { name: "Song actions" }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Delete" }));
  expect(deleted()).toEqual([]);
  fireEvent.click(screen.getByRole("menuitem", { name: "Move to trash?" }));
  await waitFor(() => expect(screen.queryByRole("article", { name: "Beta" })).toBeNull());
  expect(deleted()).toEqual(["Beta"]);
  expect(await box("Alpha")).toHaveProperty("checked", true);
});
