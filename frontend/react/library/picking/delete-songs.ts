import { backend } from "../../../backend";
import { modelErrorText } from "../../../expert-mode";
import { pathErrorText } from "../../../path-dialogs";
import type { Song } from "../../../types";

export interface DeleteFailure { song: Song; error: unknown }

/** The library offers no deletion for songs that wait or are being created. */
export const isDeletable = (song: Song) => song.status !== "queued" && song.status !== "running";

/** Delete the songs one after another. A song that cannot be deleted does not stop the others. */
export async function deleteSongs(songs: Song[], onDeleted: (id: string) => void): Promise<DeleteFailure[]> {
  const failures: DeleteFailure[] = [];
  for (const song of songs) {
    try {
      await backend.remove(song.id);
      onDeleted(song.id);
    } catch (error) {
      failures.push({ song, error });
    }
  }
  return failures;
}

/** Explain why a song was kept. The backend refuses songs with an unfinished version or master. */
export function deleteFailureText(error: unknown, t: (key: string, ...args: (string | number)[]) => string): string {
  const message = pathErrorText(modelErrorText(error, t));
  return message === "Cancel the song before deleting it" ? t("library_delete_active") : message;
}
