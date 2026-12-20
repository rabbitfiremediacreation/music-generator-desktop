// @vitest-environment happy-dom
import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, screen, within } from "@testing-library/react";
import catalog from "../../../models/catalog.json";
import { renderFlash } from "../../flash/test-support";
import { setLang, t } from "../../i18n.js";
import type { ModelSelection, RemixOrigin, Song } from "../../types";
import { SongRow } from "./SongRow";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null), convertFileSrc: (path: string) => path }));

beforeEach(() => setLang("de"));
afterEach(cleanup);

const aceStep: ModelSelection = { provider: "ace-step", synthesis: "acestep-v15-turbo-Q8_0.gguf", language: "1.7B" };
const selection = (provider: string) => catalog.profiles.find(profile => profile.selection.provider === provider)!.selection;
const flash: RemixOrigin = { engine: "ace-music-flash", model_selection: selection("ace-music-flash") };

/** Render an ACE-Step remix and return its row and, opened, its usage dialog. */
function showRemix(origin?: RemixOrigin, patch: Partial<Song> = {}) {
  const song: Song = {
    id: "remix", group_id: "remix", created_at: "2026-12-20T10:00:00Z", finished_at: null, status: "done", message: null, title: "Remix",
    caption: "Funk", lyrics: null, seed: 1, engine: "acestep_cpp", file: "remix.wav", path: "/songs/remix.wav", audio_missing: false,
    favorite: false, folder_id: null, letter: "", result_meta: { duration: 60, duration_source: "wav" },
    params: { model_selection: aceStep, reference_audio: "a".repeat(64), remix: { mode: "extend", source_song_id: "source", origin } }, ...patch,
  };
  renderFlash(<SongRow song={song} folders={[]} selection={null} armed={false} onArm={() => false} onDisarm={() => {}}
    onError={() => {}} newGroup={false} exportFormats={["wav"]} onReuse={() => {}} />);
  const row = within(screen.getByRole("article"));
  fireEvent.click(row.getByRole("button", { name: t("song_actions") }));
  fireEvent.click(screen.getByRole("menuitem", { name: t("song_usage_terms") }));
  return { row, dialog: within(screen.getByRole("dialog", { name: t("song_usage_terms") })) };
}

it("names a Flash source with its license, terms, sources and the ACE Music link beside the song's own terms", () => {
  const { row, dialog } = showRemix(flash);
  expect(within(row.getByRole("group", { name: "Nutzungsbedingungen" })).getByText("Songrechte ungeklärt")).toBeVisible();
  const badges = within(row.getByRole("group", { name: "Vorlage" }));
  expect(badges.getByText("ACE Music v1 Flash Community License")).toBeVisible();
  expect(badges.getByText("Nutzungsauflagen")).toBeVisible();
  expect(badges.queryByText("Referenzrechte prüfen")).toBeNull();

  expect(dialog.getByText(/Die Rechte zur Veröffentlichung und Monetarisierung für diesen lokalen Modellstand/)).toBeVisible();
  const source = within(dialog.getByRole("region", { name: "Vorlage" }));
  expect(source.getByRole("heading")).toHaveTextContent("Vorlage: ACE Music v1 Flash");
  expect(source.getByRole("link", { name: "ACE Music" })).toHaveAttribute("href", "https://acemusic.ai");
  expect(source.getByText(/Beachte auch die Nutzungsbedingungen der Vorlage/)).toBeVisible();
  expect(source.getByText("ACE Music v1 Flash Community License")).toBeVisible();
  expect(source.getByText(/ACE Music beansprucht keine Rechte an deinen Ergebnissen/)).toBeVisible();
  expect(source.getAllByRole("link", { name: /^Quelle/ }).length).toBeGreaterThan(0);
  expect(screen.getAllByRole("link", { name: "ACE Music" })).toHaveLength(2);
});

it("applies the same rule to other models without linking ACE Music", () => {
  const { row, dialog } = showRemix({ engine: "mulacover", model_selection: selection("mulacover") });
  expect(within(row.getByRole("group", { name: "Vorlage" })).getByText("Nichtkommerzielle Nutzung")).toBeVisible();
  expect(within(dialog.getByRole("region", { name: "Vorlage" })).getByText(/nur nichtkommerziell/)).toBeVisible();
  expect(screen.queryByRole("link", { name: "ACE Music" })).toBeNull();
});

it("prefers the terms recorded with the source over the current catalog", () => {
  const output_usage = { text: "Recorded", text_de: "Damalige Bedingungen", source_urls: ["https://example.org/terms"] };
  const source = within(showRemix({ ...flash, output_usage }).dialog.getByRole("region", { name: "Vorlage" }));
  expect(source.getByText("Damalige Bedingungen")).toBeVisible();
  expect(source.getByRole("link", { name: "Quelle" })).toHaveAttribute("href", "https://example.org/terms");
});

it.each<[string, Partial<Song>]>([
  ["a remix without a known other model", {}],
  ["an imported recording", { engine: null, params: {} }],
  ["a song of its own", { params: { model_selection: aceStep } }],
])("shows no source terms for %s", (_name, patch) => {
  const { row, dialog } = showRemix(undefined, patch);
  expect(row.queryByText(/^Vorlage/)).toBeNull();
  expect(dialog.queryByRole("region")).toBeNull();
});
