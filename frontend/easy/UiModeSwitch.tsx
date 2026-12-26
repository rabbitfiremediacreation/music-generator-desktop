import { useI18n } from "../react/i18n";
import { uiModes, type UiMode } from "./ui-mode";
import "./easy.css";

const names: Record<UiMode, string> = { easy: "Easy", advanced: "Advanced" };

/** Switch between the reduced and the full interface from the title bar. */
export function UiModeSwitch({ mode, onChange }: { mode: UiMode; onChange: (mode: UiMode) => void }) {
  const { t } = useI18n();
  return <div className="ui-mode-switch" role="group" aria-label={t("ui_mode")}>
    {uiModes.map(value => <button key={value} type="button" aria-pressed={value === mode}
      onClick={() => { if (value !== mode) onChange(value); }}>{names[value]}</button>)}
  </div>;
}
