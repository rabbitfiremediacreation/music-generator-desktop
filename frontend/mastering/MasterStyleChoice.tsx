import { useQuery } from "@tanstack/react-query";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { MasterChoice } from "./MasterChoice";
import { MasterPercent } from "./MasterPercent";
import { DEFAULT_STYLE_AMOUNT, MASTER_STYLES, type MasterOptions, type MasterStyle } from "./types";

const AUTOMATIC = "automatic";
type Choice = MasterStyle | typeof AUTOMATIC;

interface Props { song: string; value: MasterOptions; disabled: boolean; onChange: (options: MasterOptions) => void }

/** The style whose target curve the master follows and how far it may reach beyond the preset. "Automatic" names the style the app detects from the song. */
export function MasterStyleChoice({ song, value, disabled, onChange }: Props) {
  const { t } = useI18n();
  const detected = useQuery({ queryKey: ["master-style", song], queryFn: () => backend.masterStyle(song), retry: false });
  const automatic = detected.data ? `${t("master_style_automatic")} (${t(`master_style_${detected.data}`)})` : t("master_style_automatic");
  const options = [{ value: AUTOMATIC as Choice, label: automatic }, ...MASTER_STYLES.map(style => ({ value: style as Choice, label: t(`master_style_${style}`) }))];
  const neutral = (value.style ?? detected.data) === "neutral";
  return <>
    <MasterChoice legend={t("master_style")} value={value.style ?? AUTOMATIC} disabled={disabled} hint={t("master_style_hint")} options={options}
      onChange={choice => onChange({ ...value, style: choice === AUTOMATIC ? null : choice })} />
    <MasterPercent label={t("master_style_amount")} hint={t("master_style_amount_hint")} value={value.style_amount ?? DEFAULT_STYLE_AMOUNT}
      disabled={disabled || neutral} onChange={style_amount => onChange({ ...value, style_amount })} />
  </>;
}
