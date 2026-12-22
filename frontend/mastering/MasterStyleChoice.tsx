import { useQuery } from "@tanstack/react-query";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { MasterChoice } from "./MasterChoice";
import { MasterPercent } from "./MasterPercent";
import { curvesQuery } from "./curves";
import { DEFAULT_STYLE_AMOUNT, MASTER_STYLES, type MasterOptions, type MasterStyle } from "./types";

const AUTOMATIC = "automatic";
/** Own curves are chosen by their id, which no style shares. */
type Choice = MasterStyle | typeof AUTOMATIC | (string & {});
const isStyle = (choice: Choice): choice is MasterStyle => MASTER_STYLES.some(style => style === choice);

interface Props { song: string; value: MasterOptions; disabled: boolean; onChange: (options: MasterOptions) => void }

/**
 * The style or own curve whose target curve the master follows and how far it may reach beyond the preset.
 * "Automatic" names the style the app detects from the song.
 * Own curves follow the styles and are marked, because a name may be the same as that of a style. A chosen curve that was deleted stays visible, because the app never picks another one instead.
 */
export function MasterStyleChoice({ song, value, disabled, onChange }: Props) {
  const { t } = useI18n();
  const detected = useQuery({ queryKey: ["master-style", song], queryFn: () => backend.masterStyle(song), retry: false });
  const automatic = detected.data ? `${t("master_style_automatic")} (${t(`master_style_${detected.data}`)})` : t("master_style_automatic");
  const curves = useQuery(curvesQuery()), own = curves.data ?? [], chosen = value.curve?.id;
  const deleted = chosen && curves.data && !own.some(curve => curve.id === chosen);
  const options: { value: Choice; label: string }[] = [
    { value: AUTOMATIC, label: automatic },
    ...MASTER_STYLES.map(style => ({ value: style, label: t(`master_style_${style}`) })),
    ...own.map(curve => ({ value: curve.id, label: t("master_curve_own", curve.name) })),
    ...(deleted ? [{ value: chosen, label: t("master_curve_deleted") }] : []),
  ];
  const choose = (choice: Choice) => onChange(choice === AUTOMATIC || isStyle(choice)
    ? { ...value, style: isStyle(choice) ? choice : null, curve: null }
    : { ...value, style: null, curve: { id: choice } });
  const neutral = !chosen && (value.style ?? detected.data) === "neutral";
  return <>
    <MasterChoice layout="wrap" legend={t("master_style")} value={chosen ?? value.style ?? AUTOMATIC} disabled={disabled} hint={t("master_style_hint")} options={options}
      onChange={choose} />
    <MasterPercent label={t("master_style_amount")} hint={t("master_style_amount_hint")} value={value.style_amount ?? DEFAULT_STYLE_AMOUNT}
      disabled={disabled || neutral} onChange={style_amount => onChange({ ...value, style_amount })} />
  </>;
}
