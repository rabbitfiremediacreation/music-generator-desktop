import { flashErrorText } from "../flash/i18n";
import { yue2ErrorText } from "../yue2/messages";
import { messages, type Language } from "./messages";

/** Text for an error code of the desktop app. The license can only be reviewed there. */
export function errorText(message: string, language: Language): string {
  if (message === "flash_consent_required") return messages[language].flashLicense;
  return flashErrorText(yue2ErrorText(message, language), language);
}
