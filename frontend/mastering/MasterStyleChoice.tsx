import { useQuery } from "@tanstack/react-query";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { MasterChoice } from "./MasterChoice";
import { MASTER_STYLES, type MasterStyle } from "./types";

const AUTOMATIC = "automatic";
type Choice = MasterStyle | typeof AUTOMATIC;

interface Props { song: string; value?: MasterStyle | null; disabled: boolean; onChange: (style: MasterStyle | null) => void }

/** The style whose target curve the master follows. "Automatic" names the style the app detects from the song. */
export function MasterStyleChoice({ song, value, disabled, onChange }: Props) {
  const { t } = useI18n();
  const detected = useQuery({ queryKey: ["master-style", song], queryFn: () => backend.masterStyle(song), retry: false });
  const automatic = detected.data ? `${t("master_style_automatic")} (${t(`master_style_${detected.data}`)})` : t("master_style_automatic");
  const options = [{ value: AUTOMATIC as Choice, label: automatic }, ...MASTER_STYLES.map(style => ({ value: style as Choice, label: t(`master_style_${style}`) }))];
  return <MasterChoice legend={t("master_style")} value={value ?? AUTOMATIC} disabled={disabled} hint={t("master_style_hint")} options={options}
    onChange={choice => onChange(choice === AUTOMATIC ? null : choice)} />;
}
