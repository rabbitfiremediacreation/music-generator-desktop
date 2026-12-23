import { useId } from "react";
import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import { MasterChoice } from "./MasterChoice";
import { MASTER_TIKTOK, type MasterOptions } from "./types";

interface Props { value: MasterOptions; disabled: boolean; onChange: (value: MasterOptions) => void }

/**
 * Prepares a master for the second encoding on TikTok. Turning it on picks the recommended level and the loudness of
 * streaming services. The loudness stays free afterwards and is kept when the optimization is turned off.
 */
export function MasterTikTok({ value, disabled, onChange }: Props) {
  const { t } = useI18n(), id = useId(), level = value.tiktok ?? "off";
  const toggle = (on: boolean) => onChange(on ? { ...value, tiktok: "mono_highs", loudness: "streaming" } : { ...value, tiktok: "off" });
  return <div className="master-tiktok">
    <Switch label={t("master_tiktok")} checked={level !== "off"} disabled={disabled} aria-describedby={`${id}-hint`}
      onChange={event => toggle(event.currentTarget.checked)} />
    <span className="small" id={`${id}-hint`}>{t("master_tiktok_hint")}</span>
    {level !== "off" && <MasterChoice layout="cards" legend={t("master_tiktok_level")} value={level} disabled={disabled}
      options={MASTER_TIKTOK.map(tiktok => ({ value: tiktok, label: t(`master_tiktok_${tiktok}`), hint: t(`master_tiktok_${tiktok}_hint`) }))}
      onChange={tiktok => onChange({ ...value, tiktok })} />}
  </div>;
}
