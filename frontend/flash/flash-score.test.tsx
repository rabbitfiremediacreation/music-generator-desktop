// @vitest-environment happy-dom
import { cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setLang } from "../i18n.js";
import { FlashSongDetails } from "./FlashSongDetails";
import { scoreProblem } from "./score-messages";
import { flashSong, renderFlash } from "./test-support";

const mocks = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path, Channel: class {} }));

beforeEach(() => { setLang("de"); mocks.invoke.mockReset(); });
afterEach(cleanup);

it("exports the planned score and says that it is no transcription", async () => {
  mocks.invoke.mockImplementation(async (name: string) => {
    if (name === "export_file") throw "flash_score_notation:12:(3EFG";
  });
  renderFlash(<FlashSongDetails song={flashSong()} onReuse={() => {}} />);
  expect(screen.getByText(/keine Mitschrift der Aufnahme/)).toBeTruthy();
  fireEvent.click(screen.getByRole("button", { name: "Als MIDI exportieren", hidden: true }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("export_file", { request: expect.objectContaining({
    kind: "score_midi", id: "song", filename: "Harbour.mid",
  }) }));
  expect(await screen.findByText(/Zeile 12 .*\(3EFG/)).toBeTruthy();
});

it("explains every problem the score reader reports", () => {
  expect(scoreProblem(new Error("flash_score_header::Q:"), "en")).toContain("Q:");
  expect(scoreProblem(new Error("flash_score_chord:9:A:x"), "en")).toContain("Line 9 of the score contains a chord the app does not know: A:x");
  expect(scoreProblem(new Error("flash_score_bar:4:"), "de")).toContain("Zeile 4");
  expect(scoreProblem(new Error("flash_score_missing"), "de")).toBe("Zu diesem Song ist keine Partitur gespeichert.");
  expect(scoreProblem(new Error("disk full"), "de")).toBe("disk full");
});
