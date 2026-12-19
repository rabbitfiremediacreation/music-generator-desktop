import { cyberRotations, type CyberRotation } from "../../cybertek/settings";
import { useI18n } from "../i18n";

interface Props {
  label: string;
  value: CyberRotation;
  disabled?: boolean;
  onChange: (rotation: CyberRotation) => void;
}

/** When a part of the look moves on to its next variant. */
export function RotationSelect({ label, value, disabled, onChange }: Props) {
  const { t } = useI18n();
  return <label className="field">
    <span className="lbl">{label}</span>
    <select value={value} disabled={disabled} onChange={event => onChange(event.currentTarget.value as CyberRotation)}>
      {cyberRotations.map(id => <option key={id} value={id}>{t(`cyber_rotation_${id}`)}</option>)}
    </select>
  </label>;
}
