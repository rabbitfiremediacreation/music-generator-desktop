import { flashErrorText } from "../flash/i18n";
import { yue2ErrorText } from "../yue2/messages";
import { messages, type Language } from "./messages";

const mobileTexts = {
  flash_consent_required: "flashLicense", extend_result_invalid: "extendInvalid", extend_result_silent: "extendSilent",
} as const;

/** Text for an error code of the desktop app. Codes without a text of their own stay as they are. */
export function errorText(message: string, language: Language): string {
  const key = mobileTexts[message as keyof typeof mobileTexts];
  if (key) return messages[language][key];
  return flashErrorText(yue2ErrorText(message, language), language);
}
