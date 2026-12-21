import { useQuery } from "@tanstack/react-query";
import { useId } from "react";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { MasterChoice } from "./MasterChoice";
import { DEFAULT_STYLE_AMOUNT, MASTER_STYLES, type MasterOptions, type MasterStyle } from "./types";

const AUTOMATIC = "automatic";
type Choice = MasterStyle | typeof AUTOMATIC;

interface Props { song: string; value: MasterOptions; disabled: boolean; onChange: (options: MasterOptions) => void }

/** The style whose target curve the master follows and how far it may reach beyond the preset. "Automatic" names the style the app detects from the song. */
export function MasterStyleChoice({ song, value, disabled, onChange }: Props) {
  const { t, language } = useI18n(), id = useId();
  const detected = useQuery({ queryKey: ["master-style", song], queryFn: () => backend.masterStyle(song), retry: false });
  const automatic = detected.data ? `${t("master_style_automatic")} (${t(`master_style_${detected.data}`)})` : t("master_style_automatic");
  const options = [{ value: AUTOMATIC as Choice, label: automatic }, ...MASTER_STYLES.map(style => ({ value: style as Choice, label: t(`master_style_${style}`) }))];
  const amount = value.style_amount ?? DEFAULT_STYLE_AMOUNT;
  const text = (amount / 100).toLocaleString(language, { style: "percent" });
  const neutral = (value.style ?? detected.data) === "neutral";
  return <>
    <MasterChoice legend={t("master_style")} value={value.style ?? AUTOMATIC} disabled={disabled} hint={t("master_style_hint")} options={options}
      onChange={choice => onChange({ ...value, style: choice === AUTOMATIC ? null : choice })} />
    <div className="master-style-amount">
      <label>
        <span>{t("master_style_amount")}</span>
        <input type="range" min={0} max={100} step={10} value={amount} disabled={disabled || neutral} aria-valuetext={text} aria-describedby={`${id}-hint`}
          onChange={event => onChange({ ...value, style_amount: event.currentTarget.valueAsNumber })} />
        <output>{text}</output>
      </label>
      <span className="small" id={`${id}-hint`}>{t("master_style_amount_hint")}</span>
    </div>
  </>;
}
