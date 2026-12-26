import { AcemusicCppDialog } from "../../labs/AcemusicCppDialog";
import { FlashVulkanDialog } from "../../labs/FlashVulkanDialog";
import { LabsEngineSettings } from "../../labs/LabsEngineSettings";
import { Switch } from "../../Switch";
import { useI18n } from "../i18n";
import type { useSettingsDraft } from "./useSettingsDraft";

/** macOS has no use for the support of older graphics cards, and only macOS has a trainer for LoRAs and a host for VST 3 effects. */
export function LabsSettings({ state, platform }: { state: ReturnType<typeof useSettingsDraft>; platform: string }) {
  const { t } = useI18n();
  const { draft, change } = state;
  if (!draft) return null;
  return <div className="settings-section">
    <Switch className="settings-toggle" name="labs_new_lyrics" label={t("labs_new_lyrics")}
      checked={!!draft.labs_new_lyrics} aria-describedby="labsNewLyricsWarning labsNewLyricsHint"
      onChange={event => change({ labs_new_lyrics: event.target.checked })} />
    <p id="labsNewLyricsWarning" className="small"><strong>{t("labs_new_lyrics_warning")}</strong></p>
    <p id="labsNewLyricsHint" className="small">{t("labs_new_lyrics_hint")}</p>
    <Switch className="settings-toggle" name="labs_chord_sheet" label={t("labs_chord_sheet")}
      checked={!!draft.labs_chord_sheet} aria-describedby="labsChordSheetWarning labsChordSheetHint"
      onChange={event => change({ labs_chord_sheet: event.target.checked })} />
    <p id="labsChordSheetWarning" className="small"><strong>{t("labs_chord_sheet_warning")}</strong></p>
    <p id="labsChordSheetHint" className="small">{t("labs_chord_sheet_hint")}</p>
    {platform === "macos" ? <>
      <Switch className="settings-toggle" name="labs_training" label={t("labs_training")}
        checked={!!draft.labs_training} aria-describedby="labsTrainingWarning labsTrainingHint"
        onChange={event => change({ labs_training: event.target.checked })} />
      <p id="labsTrainingWarning" className="small"><strong>{t("labs_training_warning")}</strong></p>
      <p id="labsTrainingHint" className="small">{t("labs_training_hint")}</p>
      <Switch className="settings-toggle" name="labs_vst3" label={t("labs_vst3")}
        checked={!!draft.labs_vst3} aria-describedby="labsVst3Warning labsVst3Hint"
        onChange={event => change({ labs_vst3: event.target.checked })} />
      <p id="labsVst3Warning" className="small"><strong>{t("labs_vst3_warning")}</strong></p>
      <p id="labsVst3Hint" className="small">{t("labs_vst3_hint")}</p>
    </> : <>
      <Switch className="settings-toggle" name="labs_older_gpus" label={t("labs_older_gpus")}
        checked={!!draft.labs_older_gpus} aria-describedby="labsOlderGpusHint"
        onChange={event => change({ labs_older_gpus: event.target.checked })} />
      <p id="labsOlderGpusHint" className="small">{t("labs_older_gpus_hint")}</p>
    </>}
    <LabsEngineSettings engine="labs_flash_vulkan" variant={{ language_model: "lm" }} Dialog={FlashVulkanDialog}
      enabled={!!draft.labs_flash_vulkan} onChange={labs_flash_vulkan => change({ labs_flash_vulkan })} />
    <LabsEngineSettings engine="labs_acemusic_cpp" variant={{ quantization: "Q8_0" }} Dialog={AcemusicCppDialog}
      enabled={!!draft.labs_acemusic_cpp} onChange={labs_acemusic_cpp => change({ labs_acemusic_cpp })} />
  </div>;
}
