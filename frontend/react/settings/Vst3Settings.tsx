import { Switch } from "../../Switch";
import { useI18n } from "../i18n";

/** The switch for VST 3 effects in mastering with its warning. */
export function Vst3Settings({ enabled, onChange }: { enabled: boolean; onChange: (enabled: boolean) => void }) {
  const { t } = useI18n();
  return <div className="labs-setting">
    <Switch className="settings-toggle" name="labs_vst3" label={t("labs_vst3")}
      checked={enabled} aria-describedby="labsVst3Warning labsVst3Hint"
      onChange={event => onChange(event.target.checked)} />
    <p id="labsVst3Warning" className="small"><strong>{t("labs_vst3_warning")}</strong></p>
    <p id="labsVst3Hint" className="small">{t("labs_vst3_hint")}</p>
  </div>;
}
