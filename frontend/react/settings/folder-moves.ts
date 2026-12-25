import { backend } from "../../backend";
import type { FolderPurpose } from "../../path-dialogs";
import type { FolderMovePreview, Settings } from "../../types";

/** A folder whose files the app can move to another place. */
export interface FolderMove {
  /** Prefix of its texts and name of its progress. */
  name: "models_folder" | "media_folder";
  purpose: FolderPurpose;
  preview: (target: string) => Promise<FolderMovePreview>;
  move: (target: string) => Promise<Settings>;
  current: (settings: Settings) => string;
  /** Whether a move also makes sense while there are no files yet. */
  allowsEmpty: boolean;
}

export const modelsMove: FolderMove = {
  name: "models_folder", purpose: "models", allowsEmpty: false,
  preview: target => backend.previewModelsFolder(target), move: target => backend.moveModels(target),
  current: settings => settings.models_dir,
};

/** An empty target stands for the data folder of the app. */
export const mediaMove: FolderMove = {
  name: "media_folder", purpose: "media", allowsEmpty: true,
  preview: target => backend.previewMediaFolder(target), move: target => backend.moveMedia(target),
  current: settings => settings.media_dir,
};
