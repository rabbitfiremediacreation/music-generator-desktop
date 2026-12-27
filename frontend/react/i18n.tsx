import { useEffect, useSyncExternalStore, type ReactNode } from "react";
import "../desktop-locales";
import "../desktop-i18n";
import "../stems-i18n";
import "../stems-locales";
import "../download-format-i18n";
import "../download-i18n";
import "../setup-i18n";
import "../cuda-setup-i18n";
import "../model-i18n";
import "../model-browser-i18n";
import "../model-profile-i18n";
import "../yue2-profile-i18n";
import "../flash/i18n";
import "../model-inventory-i18n";
import "../model-guidance-i18n";
import "../model-verification-i18n";
import "../hugging-face-i18n";
import "../expert-i18n";
import "../title-i18n";
import "../vision-i18n";
import "../cover-art-i18n";
import "../model-folder-i18n";
import "../import-i18n";
import "../path-i18n";
import "../form-preferences-i18n";
import "../text-budget-i18n";
import "../prompt-examples-i18n";
import "../inference-i18n";
import "../cpu-i18n";
import "../backend-i18n";
import "../backend-chip-i18n";
import "../settings-i18n";
import "../labs-i18n";
import "../stem-voices-i18n";
import "../labs/sound-effects-i18n";
import "../labs/messages";
import "../mastering/i18n";
import "../mastering/track-i18n";
import "../mastering/style-i18n";
import "../mastering/low-end-i18n";
import "../mastering/dynamic-eq/i18n";
import "../mastering/exciter-i18n";
import "../mastering/transients-i18n";
import "../mastering/tiktok-i18n";
import "../flash/chord-sheet/messages";
import "../flash/lead-sheet/messages";
import "../mastering/effect/i18n";
import "../mastering/curve-i18n";
import "../training/i18n";
import "../training/jobs/i18n";
import "../training/adapters/i18n";
import "../theme-image-i18n";
import "../cybertek/i18n";
import "../models-folder-i18n";
import "../media-folder-i18n";
import "../engine-i18n";
import "../mcp-i18n";
import "../problem-report-i18n";
import "../song-result-i18n";
import "../phone-access-i18n";
import "./library/picking/i18n";
import "./menu-i18n";
import "./workspace-i18n";
import "../easy/messages";
import { getLanguage, setLang, subscribeLanguage, t } from "../i18n.js";
import type { Language } from "../locales";

/** React and native-dialog helpers share one reactive, persisted language selection. */
export function useI18n() {
  const language = useSyncExternalStore(subscribeLanguage, getLanguage) as Language;
  return { language, setLanguage: setLang as (language: Language) => void, t: t as (key: string, ...args: (string | number)[]) => string };
}

export function I18nProvider({ children }: { children: ReactNode }) {
  const { language } = useI18n();
  useEffect(() => { document.documentElement.lang = language; }, [language]);
  return children;
}
