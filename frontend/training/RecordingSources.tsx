import { useMutation } from "@tanstack/react-query";
import { useState, type DragEvent } from "react";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { songLabel } from "../song-result";
import type { Song } from "../types";
import { trainingApi } from "./api";
import { droppedFiles } from "./dropped-files";
import { LibraryPicker } from "./LibraryPicker";
import type { Imports } from "./useImports";

/** All ways to add recordings: dropped files and folders, dialogs, and songs of the library. */
export function RecordingSources({ dataset, imports: { busy, start } }: { dataset: string; imports: Imports }) {
  const { t } = useI18n(), [dragging, setDragging] = useState(false), [library, setLibrary] = useState(false);
  const pick = useMutation({
    mutationFn: async (folder: boolean) => {
      const files = await trainingApi.pick(t(folder ? "training_folder" : "training_files"), t("training_recordings"), folder);
      if (files?.length === 0) throw new Error("training_folder_empty");
      return files ?? [];
    },
    onSuccess: files => void start(dataset, files.map(({ id, name }) => ({ name, run: () => trainingApi.importFile(dataset, id) }))),
  });
  const drop = useMutation({
    mutationFn: async (data: DataTransfer) => {
      const files = await droppedFiles(data);
      if (!files.length) throw new Error("training_folder_empty");
      return files;
    },
    onSuccess: files => void start(dataset, files.map(file => ({ name: file.name, run: () => trainingApi.upload(dataset, file) }))),
  });
  const addSongs = (songs: Song[]) => {
    setLibrary(false);
    void start(dataset, songs.map(song => ({ name: songLabel(song), run: () => trainingApi.importSong(dataset, song.id) })));
  };
  const blocked = busy || pick.isPending || drop.isPending, error = pick.error ?? drop.error;
  const onDragOver = (event: DragEvent) => {
    if (!event.dataTransfer.types.includes("Files")) return;
    event.preventDefault();
    setDragging(!blocked);
  };
  const onDrop = (event: DragEvent) => {
    event.preventDefault();
    setDragging(false);
    pick.reset();
    if (!blocked) drop.mutate(event.dataTransfer);
  };
  const choose = (folder: boolean) => { drop.reset(); pick.mutate(folder); };
  return <section className="training-sources" aria-label={t("training_import")} data-dragging={dragging || undefined}
    onDragOver={onDragOver} onDragLeave={() => setDragging(false)} onDrop={onDrop}>
    <p>{t("training_drop")}</p>
    <div>
      <button type="button" className="sek" disabled={blocked} onClick={() => choose(false)}>{t("training_files")}</button>
      <button type="button" className="sek" disabled={blocked} onClick={() => choose(true)}>{t("training_folder")}</button>
      <button type="button" className="sek" disabled={blocked} onClick={() => setLibrary(true)}>{t("training_library")}</button>
    </div>
    <p className="small">{t("training_formats")}</p>
    {error && <ErrorState error={error} />}
    {library && <LibraryPicker onAdd={addSongs} onClose={() => setLibrary(false)} />}
  </section>;
}
