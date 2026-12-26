import { audioFormats, type AudioFormat } from "./audio-formats";
import { backend } from "./backend";
import { heardExtension } from "./mastering/playback";
import { songMachineGeneratedBy } from "./song-result";
import type { ChordSheetPdf, ExportRequest, Song } from "./types";
import { t } from "./i18n.js";

export async function exportSong(song: Song, lyrics = false, format?: AudioFormat): Promise<void> {
  const kind = lyrics ? "lyrics" : song.output_kind === "midi" ? "midi" : "audio";
  const selected = kind === "audio" ? format ?? (await backend.settings()).export_format : null;
  const sourceExtension = heardExtension(song) || "wav";
  const audioExtension = selected && (format || selected !== "wav") ? audioFormats[selected]?.extension ?? sourceExtension : sourceExtension;
  const ext = kind === "lyrics" ? "txt" : kind === "midi" ? "mid" : audioExtension;
  const purpose = kind === "audio" && songMachineGeneratedBy(song) ? "export_generated_audio" : `export_${kind}`;
  await performExport({ kind, id: song.id, folder: null, extension: ext, title: t(`dialog_${purpose}`), ...(kind === "audio" && format ? { format } : {}) });
}

/** Export the score the model planned for a song as MIDI. */
export async function exportScoreMidi(song: Song): Promise<void> {
  await performExport({ kind: "score_midi", id: song.id, folder: null, extension: "mid", title: t("dialog_export_midi") });
}

/** Save the sheet as PDF, as the user corrected it; `false` means that they cancelled the dialog. */
export async function exportChordSheet(song: Song, sheet: ChordSheetPdf): Promise<boolean> {
  return performExport({ kind: "chord_sheet", id: song.id, folder: null, extension: "pdf", title: t("chord_sheet_save"), sheet });
}

export async function exportFolder(folder: string, format?: AudioFormat): Promise<void> {
  await performExport({ kind: "zip", id: null, folder, extension: "zip", title: t("dialog_export_zip"), ...(format ? { format } : {}) });
}

/** The backend names the file after the song or folder and shows the native save dialog; a cancelled dialog resolves to `false`. */
async function performExport(request: ExportRequest): Promise<boolean> {
  try {
    return await backend.export(request);
  } catch (error) {
    if (error instanceof Error) {
      if (error.message === "mp3_failed") throw new Error(t(request.format ? "audio_conversion_failed" : error.message));
      if (["audio_conversion_failed", "audio_export_format_unavailable", "audio_export_extension_mismatch"].includes(error.message) || /^(path_|dialog_)/.test(error.message)) throw new Error(t(error.message));
    }
    throw error;
  }
}
