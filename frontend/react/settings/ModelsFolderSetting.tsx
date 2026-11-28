import { useState } from "react";
import { pathErrorText, pickFolder } from "../../path-dialogs";
import { useI18n } from "../i18n";
import { ModelsFolderDialog } from "./ModelsFolderDialog";

/** Show the models folder and change it without the setup wizard and its starter download. */
export function ModelsFolderSetting({ folder, disabled = false }: { folder: string; disabled?: boolean }) {
  const { t } = useI18n();
  const [changed, setChanged] = useState<string>();
  const current = changed ?? folder;
  const [target, setTarget] = useState<string | null>(null);
  const [error, setError] = useState("");
  async function choose() {
    setError("");
    try {
      const chosen = await pickFolder("models", current, true);
      if (chosen) setTarget(chosen);
    } catch (cause) { setError(pathErrorText(cause)); }
  }
  return <div className="settings-section">
    <span className="lbl">{t("desktop_models_folder")}</span>
    <p className="small"><code>{current}</code></p>
    <div className="settings-actions">
      <button type="button" className="sek" disabled={disabled || !current} onClick={() => void choose()}>{t("models_folder_change")}</button>
    </div>
    {error && <p role="alert" className="small err">{error}</p>}
    {target && <ModelsFolderDialog target={target} onClose={() => setTarget(null)} onChanged={setChanged} />}
  </div>;
}
