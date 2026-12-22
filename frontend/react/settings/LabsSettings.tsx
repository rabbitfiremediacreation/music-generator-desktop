import { FlashVulkanSettings } from "../../labs/FlashVulkanSettings";
import { Switch } from "../../Switch";
import { useI18n } from "../i18n";
import type { useSettingsDraft } from "./useSettingsDraft";

export function LabsSettings({ state }: { state: ReturnType<typeof useSettingsDraft> }) {
  const { t } = useI18n();
  const { draft, change } = state;
  if (!draft) return null;
  return <div className="settings-section">
    <Switch className="settings-toggle" name="labs_new_lyrics" label={t("labs_new_lyrics")}
      checked={!!draft.labs_new_lyrics} aria-describedby="labsNewLyricsWarning labsNewLyricsHint"
      onChange={event => change({ labs_new_lyrics: event.target.checked })} />
    <p id="labsNewLyricsWarning" className="small"><strong>{t("labs_new_lyrics_warning")}</strong></p>
    <p id="labsNewLyricsHint" className="small">{t("labs_new_lyrics_hint")}</p>
    <FlashVulkanSettings enabled={!!draft.labs_flash_vulkan} onChange={labs_flash_vulkan => change({ labs_flash_vulkan })} />
  </div>;
}
