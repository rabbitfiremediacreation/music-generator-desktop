// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { I18N, setLang } from "../i18n.js";
import type { TrashedSong } from "../types";
import { createAppQueryClient } from "./data";
import { I18nProvider } from "./i18n";
import { TrashButton } from "./library/trash/TrashButton";

const ipc = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: ipc.invoke, convertFileSrc: (path: string, scheme = "asset") => `${scheme}:${path}` }));

let trash: TrashedSong[];
let refusal: string | null;

const trashed = (id: string, has_cover = false): TrashedSong =>
  ({ id, title: id, caption: "night", created_at: "2026-01-01T10:00:00Z", deleted_at: "2026-01-02T10:00:00Z", has_cover });

beforeEach(() => {
  setLang("en");
  trash = [trashed("Alpha", true), trashed("Beta")];
  refusal = null;
  ipc.invoke.mockReset().mockImplementation(async (name, args) => {
    if (name === "list_trash") return trash;
    if (refusal) throw refusal;
    if (name === "restore_song") trash = trash.filter(song => song.id !== args.id);
    if (name === "purge_songs") trash = trash.filter(song => !args.ids.includes(song.id));
  });
});
afterEach(cleanup);

/** Open the trash like a user and return its dialog. */
async function openTrash() {
  render(<QueryClientProvider client={createAppQueryClient()}><I18nProvider><TrashButton /></I18nProvider></QueryClientProvider>);
  fireEvent.click(await screen.findByTitle(`${trash.length} songs in the trash`));
  return within(screen.getByRole("dialog", { name: "Trash" }));
}

const press = (scope: ReturnType<typeof within>, name: string) => fireEvent.click(scope.getByRole("button", { name }));
const calls = (command: string) => ipc.invoke.mock.calls.filter(([name]) => name === command).map(([, args]) => args);
const confirmation = (name: string) => within(screen.getByRole("dialog", { name }));

it("lists deleted songs with their cover and restores one", async () => {
  const dialog = await openTrash();
  expect(dialog.getAllByRole("listitem")).toHaveLength(2);
  expect(document.querySelector(".trash-cover img")!.getAttribute("src")).toBe("cover-thumb:Alpha");
  press(dialog, "Restore Alpha");
  await waitFor(() => expect(dialog.getAllByRole("listitem")).toHaveLength(1));
  expect(calls("restore_song")).toEqual([{ id: "Alpha" }]);
  expect(calls("purge_songs")).toEqual([]);
  await waitFor(() => expect(document.activeElement).toBe(dialog.getByRole("heading", { name: "Trash" })));
});

it("deletes one song permanently only after its own confirmation", async () => {
  const dialog = await openTrash();
  press(dialog, "Permanently delete Beta");
  const question = confirmation("Permanently delete 1 song?");
  expect(question.getByText(/cannot be undone/).textContent).toContain("Stem projects are kept");
  expect(question.getAllByRole("listitem").map(item => item.textContent)).toEqual(["Beta"]);
  press(question, "Cancel");
  expect(calls("purge_songs")).toEqual([]);
  press(dialog, "Permanently delete Beta");
  press(confirmation("Permanently delete 1 song?"), "Delete permanently");
  await waitFor(() => expect(dialog.getAllByRole("listitem")).toHaveLength(1));
  expect(calls("purge_songs")).toEqual([{ ids: ["Beta"] }]);
});

it("empties the trash with exactly the songs it showed", async () => {
  const dialog = await openTrash();
  press(dialog, "Empty trash");
  trash.unshift(trashed("Later"));
  press(confirmation("Permanently delete 2 songs?"), "Delete permanently");
  await waitFor(() => expect(dialog.getAllByRole("listitem")).toHaveLength(1));
  expect(calls("purge_songs")).toEqual([{ ids: ["Alpha", "Beta"] }]);
  expect(dialog.getByRole("button", { name: "Restore Later" })).toBeTruthy();
});

it("keeps the songs and says why when deleting fails", async () => {
  const dialog = await openTrash();
  refusal = "permission denied";
  press(dialog, "Empty trash");
  press(confirmation("Permanently delete 2 songs?"), "Delete permanently");
  expect((await dialog.findByRole("alert")).textContent).toContain("permission denied");
  expect(dialog.getAllByRole("listitem")).toHaveLength(2);
});

it("has its texts in every language", () => {
  const keys = Object.keys(I18N.en).filter(key => key.startsWith("trash_"));
  expect(keys).toHaveLength(13);
  for (const [language, texts] of Object.entries(I18N)) {
    for (const key of keys) expect((texts as Record<string, unknown>)[key], `${language} ${key}`).toBeTruthy();
  }
});
