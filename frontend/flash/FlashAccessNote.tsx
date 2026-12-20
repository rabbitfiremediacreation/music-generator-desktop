import { useI18n } from "../react/i18n";
import { flashText } from "./messages";
import { FLASH_PROVIDER } from "./profile";

/** Shown where other devices get access to the app while Flash is the selected engine. */
export function FlashAccessNote({ provider }: { provider?: string }) {
  const { language } = useI18n();
  return provider === FLASH_PROVIDER ? <p className="small">{flashText(language).access_note}</p> : null;
}
