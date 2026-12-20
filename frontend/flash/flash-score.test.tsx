// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang, t } from "../i18n.js";
import { SongRow } from "../react/library/SongRow";
import type { Song } from "../types";
import { scoreProblem } from "./score-messages";
import { flashSong, renderFlash } from "./test-support";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

beforeEach(() => {
  setLang("de");
  mocks.invoke.mockReset().mockImplementation(async (name: string) => {
    if (name === "flash_score_parts" || name === "flash_sections") return [];
    if (name === "flash_continuation") return { retake: true, extend: true };
  });
});
afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

function renderSong(song: Song) {
  const onError = vi.fn(), onReuse = vi.fn(), onRemix = vi.fn();
  renderFlash(<SongRow song={song} folders={[]} selection={null} armed={false} onArm={() => false} onDisarm={() => {}}
    onError={onError} newGroup={false} exportFormats={["wav", "mp3"]} onReuse={onReuse} onRemix={onRemix} />);
  return { onError, onReuse, onRemix };
}
const click = (name: string) => fireEvent.click(screen.getByRole("button", { name }));

it("exports the planned score and says that it is no transcription", async () => {
  mocks.invoke.mockImplementation(async (name: string) => {
    if (name === "export_file") throw "flash_score_notation:12:(3EFG";
  });
  const { onError } = renderSong(flashSong());
  click("Download");
  expect(screen.getByRole("menuitem", { name: "WAV" })).toBeTruthy();
  expect(screen.getByRole("menuitem", { name: /MP3/ })).toBeTruthy();
  fireEvent.click(screen.getByRole("menuitem", { name: "MIDI · Partitur" }));
  expect(screen.getByRole("dialog", { name: "Als MIDI exportieren" })).toBeTruthy();
  expect(screen.getByText(/keine Mitschrift der Aufnahme/)).toBeTruthy();
  expect(mocks.invoke).not.toHaveBeenCalledWith("export_file", expect.anything());
  click(t("song_export_continue"));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("export_file", { request: expect.objectContaining({
    kind: "score_midi", id: "song", filename: "Harbour.mid",
  }) }));
  await waitFor(() => expect(onError).toHaveBeenCalledOnce());
  expect(onError.mock.calls[0][0].message).toMatch(/Zeile 12 .*\(3EFG/);
});

it("offers MIDI with a stored score even when the audio is missing", () => {
  renderSong(flashSong({ audio_missing: true }));
  click("Download");
  expect(screen.getByRole("menuitem").getAttribute("aria-label")).toBe("MIDI · Partitur");
  cleanup();
  renderSong(flashSong({ result_meta: { flash: { score: null } } }));
  click("Download");
  expect(screen.queryByRole("menuitem", { name: /MIDI/ })).toBeNull();
  expect(screen.getByRole("menuitem", { name: "WAV" })).toBeTruthy();
});

it("keeps the recording remix separate and focuses the version selected from the menu", async () => {
  const { onRemix, onReuse } = renderSong(flashSong());
  click(t("song_actions"));
  fireEvent.click(screen.getByRole("menuitem", { name: "Remix aus der Aufnahme" }));
  expect(onRemix).toHaveBeenCalledWith(expect.objectContaining({ id: "song" }));
  click(t("song_actions"));
  fireEvent.click(screen.getByRole("menuitem", { name: "Neue Version …" }));
  expect(document.activeElement).toBe(screen.getByRole("radio", { name: "Anderer Stil" }));
  expect(screen.queryByRole("radio", { name: "Neuer Liedtext" })).toBeNull();
  fireEvent.click(await screen.findByRole("radio", { name: "Verlängern" }));
  const length = screen.getByRole("spinbutton");
  fireEvent.change(length, { target: { value: "112" } });
  click("Partitur");
  expect(screen.queryByRole("spinbutton")).toBeNull();
  click("Neue Version");
  expect(screen.getByRole<HTMLInputElement>("spinbutton").value).toBe("112");
  fireEvent.keyDown(length, { key: "Escape" });
  expect(document.activeElement).toBe(screen.getByRole("button", { name: "Neue Version", expanded: false }));
  expect(onReuse).not.toHaveBeenCalled();
  expect(mocks.invoke).not.toHaveBeenCalledWith("generate", expect.anything());
});

it("copies lyrics and score by mouse or keyboard without copying a text selection", async () => {
  const writeText = vi.fn().mockResolvedValue(undefined);
  vi.stubGlobal("navigator", { clipboard: { writeText } });
  const song = flashSong({ lyrics: "[Verse]\nWaves", params: { ...flashSong().params, instrumental: false } });
  renderSong(song);
  click("Harbour A");
  expect(screen.getByRole("button", { name: "Neue Version", expanded: false })).toBeTruthy();
  click("Lyrics");
  const lyrics = screen.getByRole("button", { name: "Lyrics kopieren" });
  window.getSelection()!.selectAllChildren(lyrics);
  fireEvent.click(lyrics);
  expect(writeText).not.toHaveBeenCalled();
  window.getSelection()!.removeAllRanges();
  fireEvent.click(lyrics);
  expect(await screen.findByText("Lyrics kopiert")).toBeTruthy();
  expect(writeText).toHaveBeenCalledExactlyOnceWith(song.lyrics);
  click("Partitur");
  expect(screen.queryByRole("button", { name: "Lyrics kopieren" })).toBeNull();
  const score = screen.getByRole("button", { name: "Partitur kopieren" });
  fireEvent.keyDown(score, { key: "Enter" });
  expect(await screen.findByText("Partitur kopiert")).toBeTruthy();
  expect(writeText).toHaveBeenLastCalledWith("X:1\nK:C\nCDEF|");
  writeText.mockRejectedValueOnce(new Error("denied"));
  fireEvent.keyDown(score, { key: " " });
  expect(await screen.findByText("Kopieren fehlgeschlagen")).toBeTruthy();
});

it("explains every problem the score reader reports", () => {
  expect(scoreProblem(new Error("flash_score_header::Q:"), "en")).toContain("Q:");
  expect(scoreProblem(new Error("flash_score_chord:9:A:x"), "en")).toContain("Line 9 of the score contains a chord the app does not know: A:x");
  expect(scoreProblem(new Error("flash_score_bar:4:"), "de")).toContain("Zeile 4");
  expect(scoreProblem(new Error("flash_score_missing"), "de")).toBe("Zu diesem Song ist keine Partitur gespeichert.");
  expect(scoreProblem(new Error("disk full"), "de")).toBe("disk full");
});
