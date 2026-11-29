import type { Update } from "../types";
import type { useI18n } from "./i18n";

export const updateCheckKey = ["updates", "check"] as const;

export function updateStatus(result: Update, t: ReturnType<typeof useI18n>["t"]) {
  if (result.native) return "";
  if (result.available) {
    const versions = `${result.current} → ${result.latest}`;
    return result.return_to_stable ? `${t("upd_return_to_stable")} · ${versions}` : versions;
  }
  return result.latest ? t("upd_current", result.current) : t("upd_no_build");
}

export function updateDownloadLabel(result: Update, t: ReturnType<typeof useI18n>["t"]) {
  return t(result.return_to_stable ? "download" : "desktop_download_release");
}
