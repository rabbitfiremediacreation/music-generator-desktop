import { useState } from "react";
import { pathErrorText, pickFolder } from "../../path-dialogs";
import { useI18n } from "../i18n";
import type { FolderMove } from "./folder-moves";
import { FolderMoveDialog } from "./FolderMoveDialog";

/** Pick a folder and move the managed files there; `onMoved` receives the saved folder. */
export function FolderMoveAction({ move, folder, defaultFolder, disabled = false, onMoved }: {
  move: FolderMove; folder: string; disabled?: boolean; onMoved: (folder: string) => void;
  /** Offers the way back to this folder. */
  defaultFolder?: string;
}) {
  const { t } = useI18n();
  const [target, setTarget] = useState<string | null>(null);
  const [error, setError] = useState("");
  async function choose() {
    setError("");
    try {
      const chosen = await pickFolder(move.purpose, folder, true);
      if (chosen) setTarget(chosen);
    } catch (cause) { setError(pathErrorText(cause)); }
  }
  return <>
    <div className="settings-actions">
      <button type="button" className="sek" disabled={disabled} onClick={() => void choose()}>{t(`${move.name}_open`)}</button>
      {defaultFolder && defaultFolder !== folder && <button type="button" className="sek" disabled={disabled} onClick={() => { setError(""); setTarget(""); }}>{t(`${move.name}_reset`)}</button>}
    </div>
    {error && <p role="alert" className="small err">{error}</p>}
    {target != null && <FolderMoveDialog move={move} target={target} label={target || defaultFolder} onClose={() => setTarget(null)} onChanged={onMoved} />}
  </>;
}
