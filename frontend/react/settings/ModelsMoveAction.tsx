import { useState } from "react";
import { pathErrorText, pickFolder } from "../../path-dialogs";
import { useI18n } from "../i18n";
import { ModelsFolderDialog } from "./ModelsFolderDialog";

/** Pick a folder and move the managed models there; `onMoved` receives the saved folder. */
export function ModelsMoveAction({ folder, disabled = false, onMoved }: {
  folder: string; disabled?: boolean; onMoved: (folder: string) => void;
}) {
  const { t } = useI18n();
  const [target, setTarget] = useState<string | null>(null);
  const [error, setError] = useState("");
  async function choose() {
    setError("");
    try {
      const chosen = await pickFolder("models", folder, true);
      if (chosen) setTarget(chosen);
    } catch (cause) { setError(pathErrorText(cause)); }
  }
  return <>
    <div className="settings-actions">
      <button type="button" className="sek" disabled={disabled} onClick={() => void choose()}>{t("models_folder_open")}</button>
    </div>
    {error && <p role="alert" className="small err">{error}</p>}
    {target && <ModelsFolderDialog target={target} onClose={() => setTarget(null)} onChanged={onMoved} />}
  </>;
}
