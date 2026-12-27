import { backend } from "./backend";
import { t } from "./i18n.js";

export type FolderPurpose = "models" | "songs" | "media" | "import_root" | "import_songs";
type Purpose = FolderPurpose | "audio_import";
const storageKey = "dialog-folders:v1";

function history(): Partial<Record<Purpose, string>> {
  try {
    const value: unknown = JSON.parse(localStorage.getItem(storageKey) || "{}");
    return value && typeof value === "object" && !Array.isArray(value) ? value : {};
  } catch { return {}; }
}

export function rememberDialogFolder(purpose: Purpose, directory: string): void {
  try { localStorage.setItem(storageKey, JSON.stringify({ ...history(), [purpose]: directory })); }
  catch { /* Native selection also works when preferences cannot be stored. */ }
}

const remembered = (purpose: Purpose): string | null => {
  const value = history()[purpose];
  return typeof value === "string" ? value : null;
};

export async function dialogDirectory(purpose: Purpose, current = ""): Promise<string> {
  return backend.dialogDirectory(current.trim() || null, remembered(purpose));
}

/**
 * The backend opens the native dialog and only accepts folders chosen there.
 * Persist access only for destinations; import sources need a session grant.
 */
export async function pickFolder(purpose: FolderPurpose, current = "", persistAccess = false): Promise<string | null> {
  const chosen = await backend.pickFolder({ title: t(`dialog_${purpose}`), current: current.trim() || null, remembered: remembered(purpose), persist: persistAccess });
  if (typeof chosen !== "string") return null;
  rememberDialogFolder(purpose, chosen);
  return chosen;
}

export function pathErrorText(error: unknown): string {
  const message = error instanceof Error ? error.message : String(error);
  return /^(path_|audio_|dialog_)/.test(message) ? t(message) : message;
}
