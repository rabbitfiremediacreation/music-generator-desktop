import { rerecordText } from "../../rerecord/messages";
import { Switch } from "../../Switch";
import { useI18n } from "../i18n";

/** The switch for recording a score again with the other model, and its warning. */
export function RerecordSettings({ enabled, onChange }: { enabled: boolean; onChange: (enabled: boolean) => void }) {
  const text = rerecordText(useI18n().language);
  return <div className="labs-setting">
    <Switch className="settings-toggle" name="labs_rerecord" label={text.labs}
      checked={enabled} aria-describedby="labsRerecordWarning labsRerecordHint"
      onChange={event => onChange(event.target.checked)} />
    <p id="labsRerecordWarning" className="small"><strong>{text.labs_warning}</strong></p>
    <p id="labsRerecordHint" className="small">{text.labs_hint}</p>
  </div>;
}
