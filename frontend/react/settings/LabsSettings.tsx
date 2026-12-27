import { AcemusicCppDialog } from "../../labs/AcemusicCppDialog";
import { FlashVulkanDialog } from "../../labs/FlashVulkanDialog";
import { LabsEngineSettings } from "../../labs/LabsEngineSettings";
import { Switch } from "../../Switch";
import { useI18n } from "../i18n";
import { RerecordSettings } from "./RerecordSettings";
import { useStemVoices } from "../stems/useStemVoices";
import type { useSettingsDraft } from "./useSettingsDraft";
import { Vst3Settings } from "./Vst3Settings";

/** macOS has no use for the support of older graphics cards, and only macOS has a trainer for LoRAs. Linux has no host for VST 3 effects. */
export function LabsSettings({ state, platform }: { state: ReturnType<typeof useSettingsDraft>; platform: string }) {
  const { t } = useI18n();
  const { draft, change } = state;
  const voices = useStemVoices().overview.data;
  if (!draft) return null;
  const vst3 = <Vst3Settings enabled={!!draft.labs_vst3} onChange={labs_vst3 => change({ labs_vst3 })} />;
  return <div className="settings-section labs-settings">
    <div className="labs-setting">
      <Switch className="settings-toggle" name="labs_new_lyrics" label={t("labs_new_lyrics")}
        checked={!!draft.labs_new_lyrics} aria-describedby="labsNewLyricsWarning labsNewLyricsHint"
        onChange={event => change({ labs_new_lyrics: event.target.checked })} />
      <p id="labsNewLyricsWarning" className="small"><strong>{t("labs_new_lyrics_warning")}</strong></p>
      <p id="labsNewLyricsHint" className="small">{t("labs_new_lyrics_hint")}</p>
    </div>
    {voices?.supported && <>
      <div className="labs-setting">
        <Switch className="settings-toggle" name="labs_voices" label={t("labs_voices")}
          checked={!!draft.labs_voices} aria-describedby="labsVoicesWarning labsVoicesHint"
          onChange={event => change({ labs_voices: event.target.checked })} />
        <p id="labsVoicesWarning" className="small"><strong>{t("labs_voices_warning")}</strong></p>
        <p id="labsVoicesHint" className="small">{t("labs_voices_hint")}</p>
      </div>
    </>}
    <div className="labs-setting">
      <Switch className="settings-toggle" name="labs_sound_effects" label={t("labs_sound_effects")}
        checked={!!draft.labs_sound_effects} aria-describedby="labsSoundEffectsWarning labsSoundEffectsHint"
        onChange={event => change({ labs_sound_effects: event.target.checked })} />
      <p id="labsSoundEffectsWarning" className="small"><strong>{t("labs_sound_effects_warning")}</strong></p>
      <p id="labsSoundEffectsHint" className="small">{t("labs_sound_effects_hint")}</p>
    </div>
    <div className="labs-setting">
      <Switch className="settings-toggle" name="labs_chord_sheet" label={t("labs_chord_sheet")}
        checked={!!draft.labs_chord_sheet} aria-describedby="labsChordSheetWarning labsChordSheetHint"
        onChange={event => change({ labs_chord_sheet: event.target.checked })} />
      <p id="labsChordSheetWarning" className="small"><strong>{t("labs_chord_sheet_warning")}</strong></p>
      <p id="labsChordSheetHint" className="small">{t("labs_chord_sheet_hint")}</p>
    </div>
    <div className="labs-setting">
      <Switch className="settings-toggle" name="labs_lead_sheet" label={t("labs_lead_sheet")}
        checked={!!draft.labs_lead_sheet} aria-describedby="labsLeadSheetWarning labsLeadSheetHint"
        onChange={event => change({ labs_lead_sheet: event.target.checked })} />
      <p id="labsLeadSheetWarning" className="small"><strong>{t("labs_lead_sheet_warning")}</strong></p>
      <p id="labsLeadSheetHint" className="small">{t("labs_lead_sheet_hint")}</p>
    </div>
    {platform === "macos" ? <>
      <div className="labs-setting">
        <Switch className="settings-toggle" name="labs_training" label={t("labs_training")}
          checked={!!draft.labs_training} aria-describedby="labsTrainingWarning labsTrainingHint"
          onChange={event => change({ labs_training: event.target.checked })} />
        <p id="labsTrainingWarning" className="small"><strong>{t("labs_training_warning")}</strong></p>
        <p id="labsTrainingHint" className="small">{t("labs_training_hint")}</p>
      </div>
      {vst3}
    </> : <>
      {platform === "windows" && vst3}
      <div className="labs-setting">
        <Switch className="settings-toggle" name="labs_older_gpus" label={t("labs_older_gpus")}
          checked={!!draft.labs_older_gpus} aria-describedby="labsOlderGpusHint"
          onChange={event => change({ labs_older_gpus: event.target.checked })} />
        <p id="labsOlderGpusHint" className="small">{t("labs_older_gpus_hint")}</p>
      </div>
    </>}
    <div className="labs-setting">
      <Switch className="settings-toggle" name="labs_debug_tools" label={t("labs_debug_tools")}
        checked={!!draft.labs_debug_tools} aria-describedby="labsDebugToolsWarning labsDebugToolsHint"
        onChange={event => change({ labs_debug_tools: event.target.checked })} />
      <p id="labsDebugToolsWarning" className="small"><strong>{t("labs_debug_tools_warning")}</strong></p>
      <p id="labsDebugToolsHint" className="small">{t("labs_debug_tools_hint")}</p>
    </div>
    <RerecordSettings enabled={!!draft.labs_rerecord} onChange={labs_rerecord => change({ labs_rerecord })} />
    <LabsEngineSettings engine="labs_flash_vulkan" variant={{ language_model: "lm" }} Dialog={FlashVulkanDialog}
      enabled={!!draft.labs_flash_vulkan} onChange={labs_flash_vulkan => change({ labs_flash_vulkan })} />
    <LabsEngineSettings engine="labs_acemusic_cpp" variant={{ quantization: "Q8_0" }} Dialog={AcemusicCppDialog}
      enabled={!!draft.labs_acemusic_cpp} onChange={labs_acemusic_cpp => change({ labs_acemusic_cpp })} />
  </div>;
}
