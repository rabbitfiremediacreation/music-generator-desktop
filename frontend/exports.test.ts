import { beforeEach, expect, it, vi } from "vitest";
const mocks = vi.hoisted(() => ({ settings: vi.fn(), export: vi.fn() }));
vi.mock("./backend", () => ({ backend: mocks }));
vi.mock("./i18n.js", () => ({ t: (key: string) => `translated:${key}` }));
import { exportFolder, exportSong } from "./exports";
import type { Song } from "./types";
const song = { id: "one", title: "Rain", caption: "piano", file: "one.wav" } as Song;
const audio = { kind: "audio", id: "one", folder: null, title: "translated:dialog_export_audio" };
beforeEach(() => { vi.resetAllMocks(); mocks.settings.mockResolvedValue({ export_format: "mp3" }); mocks.export.mockResolvedValue(true); });

it("lets the backend choose the destination and only suggests the MP3 filename", async () => {
  await exportSong(song);
  expect(mocks.export).toHaveBeenCalledExactlyOnceWith({ ...audio, filename: "Rain.mp3" });
});
it.each([["wav", "wav"], ["mp3_320", "mp3"], ["aac", "aac"], ["ogg", "ogg"]] as const)(
  "exports %s with its matching extension independently of the preference", async (format, extension) => {
    await exportSong({ ...song, file: "source.mp3" }, false, format);
    expect(mocks.settings).not.toHaveBeenCalled();
    expect(mocks.export).toHaveBeenCalledWith({ ...audio, filename: `Rain.${extension}`, format });
  },
);

it("forwards the ZIP audio format for the selected folder", async () => {
  await exportFolder("collection", "ogg");
  expect(mocks.export).toHaveBeenCalledWith({ kind: "zip", id: null, folder: "collection", filename: "Music Generator.zip", title: "translated:dialog_export_zip", format: "ogg" });
});
it("keeps lyrics as text regardless of the audio setting", async () => {
  await exportSong(song, true);
  expect(mocks.settings).not.toHaveBeenCalled();
  expect(mocks.export).toHaveBeenCalledWith({ ...audio, kind: "lyrics", filename: "Rain.txt", title: "translated:dialog_export_lyrics" });
});
it("exports MIDI with its own dialog title and ignores the MP3 preference", async () => {
  await exportSong({ ...song, output_kind: "midi", file: "one.mid" });
  expect(mocks.settings).not.toHaveBeenCalled();
  expect(mocks.export).toHaveBeenCalledWith({ ...audio, kind: "midi", filename: "Rain.mid", title: "translated:dialog_export_midi" });
});

it("shows the publication disclosure during native export of generated audio", async () => {
  const generated = { ...song, result_meta: { generated_by: "MiniMax-Music3", machine_generated: true } };
  await exportSong(generated);
  expect(mocks.export).toHaveBeenCalledWith(expect.objectContaining({ title: "translated:dialog_export_generated_audio" }));
  await exportSong(generated, true);
  expect(mocks.export).toHaveBeenLastCalledWith(expect.objectContaining({ title: "translated:dialog_export_lyrics" }));
});

it("treats a cancelled native dialog as a finished export without an error", async () => {
  mocks.export.mockResolvedValue(false);
  await expect(exportSong(song)).resolves.toBeUndefined();
  await expect(exportFolder("favorites")).resolves.toBeUndefined();
});
it("never sends a destination to the backend", async () => {
  await exportSong(song); await exportSong(song, true); await exportFolder("favorites", "wav");
  for (const [request] of mocks.export.mock.calls) expect(Object.keys(request)).not.toContain("destination");
});
it("preserves folder selection and translates conversion errors", async () => {
  mocks.export.mockRejectedValue(new Error("mp3_failed"));
  await expect(exportFolder("favorites")).rejects.toThrow("translated:mp3_failed");
  expect(mocks.export).toHaveBeenCalledWith({ kind: "zip", id: null, folder: "favorites", filename: "Music Generator.zip", title: "translated:dialog_export_zip" });
});

it.each(["path_unavailable", "dialog_failed"])("translates %s reported by the native dialog", async key => {
  mocks.export.mockRejectedValue(new Error(key));
  await expect(exportSong(song)).rejects.toThrow(`translated:${key}`);
});

it("names an unconverted export after the version that is heard", async () => {
  const mastered = { ...song, file: "one.mp3", master_active: true, master: { result: {} } } as unknown as Song;
  for (const [heard, extension] of [[mastered, "wav"], [{ ...mastered, master_active: false }, "mp3"]] as const) {
    await exportSong(heard, false, "original");
    expect(mocks.export).toHaveBeenLastCalledWith(expect.objectContaining({ filename: `Rain.${extension}` }));
  }
});
