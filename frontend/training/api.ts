import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { readBlob } from "../blob-bytes";
import { MAX_FILE_BYTES, type ClipChange, type Dataset, type DatasetChange, type DatasetSummary, type RecordingAudio, type RecordingChange } from "./types";

export const trainingApi = {
  datasets: () => invoke<DatasetSummary[]>("training_datasets"),
  dataset: (id: string) => invoke<Dataset>("training_dataset", { id }),
  create: (name: string) => invoke<string>("training_create_dataset", { name }),
  update: (id: string, change: DatasetChange) => invoke<void>("training_update_dataset", { id, change }),
  delete: (id: string) => invoke<void>("training_delete_dataset", { id }),
  /** Gives keys and names, or null if the dialog was closed. */
  pick: (title: string, filter: string, folder: boolean) =>
    invoke<{ id: string; name: string }[] | null>("training_pick", { title, filter, folder }),
  importFile: (dataset: string, file: string) => invoke<void>("training_import_file", { dataset, file }),
  importSong: (dataset: string, song: string) => invoke<void>("training_import_song", { dataset, song }),
  /** Send the content of a dropped file, because the interface does not know its path. */
  async upload(dataset: string, file: File) {
    if (file.size > MAX_FILE_BYTES) throw new Error("training_file_size");
    const query = new URLSearchParams({ filename: file.name, dataset });
    const response = await fetch(`${convertFileSrc("training", "audio-analysis")}?${query}`, { method: "POST", body: await readBlob(file) });
    if (response.ok) return;
    const error: unknown = await response.json();
    throw new Error(typeof error === "string" ? error : "audio_read");
  },
  updateRecording: (id: string, change: RecordingChange) => invoke<void>("training_update_recording", { id, change }),
  removeRecording: (id: string) => invoke<void>("training_remove_recording", { id }),
  async recordingAudio(id: string): Promise<RecordingAudio> {
    const { path, peaks } = await invoke<{ path: string; peaks: number[] }>("training_recording_audio", { id });
    return { url: convertFileSrc(path), peaks };
  },
  addClip: (recording: string) => invoke<void>("training_add_clip", { recording }),
  updateClip: (id: string, change: ClipChange) => invoke<void>("training_update_clip", { id, change }),
  removeClip: (id: string) => invoke<void>("training_remove_clip", { id }),
  splitClip: (id: string, seconds: number) => invoke<void>("training_split_clip", { id, seconds }),
};
