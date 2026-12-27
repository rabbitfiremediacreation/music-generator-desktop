import { useQuery } from "@tanstack/react-query";
import { useId } from "react";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { MasterInfo } from "./MasterInfo";
import { MasterPercent } from "./MasterPercent";
import { curvesQuery } from "./curves";
import { DEFAULT_STYLE_AMOUNT, MASTER_STYLES, type MasterOptions, type MasterStyle } from "./types";

const AUTOMATIC = "automatic";
/** Own curves are chosen by their id, which no style shares. */
type Choice = MasterStyle | typeof AUTOMATIC | (string & {});
const isStyle = (choice: Choice): choice is MasterStyle => MASTER_STYLES.some(style => style === choice);

interface Props { song: string; value: MasterOptions; disabled: boolean; onChange: (options: MasterOptions) => void; onCurves: () => void }

/**
 * The style or own curve whose target curve the master follows and how far it may reach beyond the preset.
 * "Automatic" names the style the app detects from the song.
 * Own curves follow the styles and are marked, because a name may be the same as that of a style. A chosen curve that was deleted stays visible, because the app never picks another one instead.
 */
export function MasterStyleChoice({ song, value, disabled, onChange, onCurves }: Props) {
  const { t } = useI18n();
  const id = useId();
  const detected = useQuery({ queryKey: ["master-style", song], queryFn: () => backend.masterStyle(song), retry: false });
  const automatic = detected.data ? `${t("master_style_automatic")} (${t(`master_style_${detected.data}`)})` : t("master_style_automatic");
  const curves = useQuery(curvesQuery()), own = curves.data ?? [], chosen = value.curve?.id;
  const deleted = chosen && curves.data && !own.some(curve => curve.id === chosen);
  const options: { value: Choice; label: string }[] = [
    { value: AUTOMATIC, label: automatic },
    ...MASTER_STYLES.map(style => ({ value: style, label: t(`master_style_${style}`) })),
    ...own.map(curve => ({ value: curve.id, label: t(curve.width ? "master_curve_own_width" : "master_curve_own", curve.name) })),
    ...(deleted ? [{ value: chosen, label: t("master_curve_deleted") }] : []),
  ];
  const choose = (choice: Choice) => onChange(choice === AUTOMATIC || isStyle(choice)
    ? { ...value, style: isStyle(choice) ? choice : null, curve: null }
    : { ...value, style: null, curve: { id: choice } });
  const neutral = !chosen && (value.style ?? detected.data) === "neutral";
  return <fieldset className="master-style-module">
    <legend className="lbl"><span className="master-style-label">
      <label htmlFor={id}>{t("master_style")}</label>
      <MasterInfo id={`${id}-hint`} label={t("master_style")} text={t("master_style_hint")} />
      <button type="button" className="sek master-curves-open" aria-label={t("master_curves")} title={t("master_curves")}
        aria-haspopup="dialog" onClick={onCurves}>+</button>
    </span></legend>
    <select id={id} size={5} value={chosen ?? value.style ?? AUTOMATIC} disabled={disabled} aria-describedby={`${id}-hint`}
      onChange={event => choose(event.currentTarget.value)}>
      {options.map(option => <option key={option.value} value={option.value}>{option.label}</option>)}
    </select>
    <MasterPercent label={t("master_style_amount")} hint={t("master_style_amount_hint")} value={value.style_amount ?? DEFAULT_STYLE_AMOUNT}
      disabled={disabled || neutral} onChange={style_amount => onChange({ ...value, style_amount })} />
  </fieldset>;
}
