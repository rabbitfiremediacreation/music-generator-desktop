import { useMutation } from "@tanstack/react-query";
import { audioFormats, orderedAudioFormats } from "../../audio-formats";
import { backend } from "../../backend";
import type { Settings } from "../../types";
import { useI18n } from "../i18n";
import { mediaMove, modelsMove } from "./folder-moves";
import { FolderMoveAction } from "./FolderMoveAction";
import type { useSettingsDraft } from "./useSettingsDraft";

export function LibrarySettings({ state, onMoveLibrary }: {
  state: ReturnType<typeof useSettingsDraft>; onMoveLibrary: () => void;
}) {
  const { t } = useI18n();
  const { draft, pending, change } = state;
  const openFolder = useMutation({ mutationFn: backend.openSongsFolder, retry: false, networkMode: "always" });
  if (!draft) return null;
  const formats = orderedAudioFormats(undefined, draft.export_formats, draft.mp3_available);
  const formatLabel = (format: Settings["export_format"]) => audioFormats[format]?.label ?? t("download_original");
  return <>
    <div className="settings-section">
      <label className="field"><span className="lbl" title={t("desktop_songs_tip")}>{t("songs_dir")}</span><span className="path-picker"><input name="songs_dir" aria-describedby="settingsSongsHint" value={draft.songs_dir} placeholder={draft.songs_dir_default || ""} onChange={event => change({ songs_dir: event.target.value })} />
        <button type="button" className="sek" aria-label={t("desktop_browse")} onClick={() => void state.selectDirectory("songs_dir")}>{t("desktop_browse")}</button>
      </span><span id="settingsSongsHint" className="small">{t("desktop_songs_tip")}</span></label>
      <div className="settings-actions">
        <button type="button" className="sek" disabled={openFolder.isPending} onClick={() => openFolder.mutate()}>{t("settings_open_folder")}</button>
        <button type="button" className="sek" disabled={pending} onClick={onMoveLibrary}>{t("import_move_title")}</button>
      </div>
      {openFolder.error && <p role="alert" className="small err">{t("settings_open_folder_failed")}</p>}
    </div>
    <div className="settings-section">
      <label className="field"><span className="lbl">{t("desktop_models_folder")}</span><span className="path-picker"><input name="models_dir" aria-describedby="settingsModelsHint" value={draft.models_dir} placeholder={draft.models_dir_default || ""} onChange={event => change({ models_dir: event.target.value })} />
        <button type="button" className="sek" aria-label={`${t("desktop_browse")} ${t("desktop_models_folder")}`} onClick={() => void state.selectDirectory("models_dir")}>{t("desktop_browse")}</button>
      </span><span id="settingsModelsHint" className="small">{t("settings_models_folder_hint")}</span></label>
      <FolderMoveAction move={modelsMove} folder={draft.models_dir} disabled={pending} onMoved={models_dir => state.acceptFolder({ models_dir })} />
    </div>
    <div className="settings-section">
      <label className="field"><span className="lbl">{t("media_folder_label")}</span><input name="media_dir" readOnly aria-describedby="settingsMediaHint" value={draft.media_dir} /><span id="settingsMediaHint" className="small">{t("media_folder_hint")}</span></label>
      <FolderMoveAction move={mediaMove} folder={draft.media_dir} defaultFolder={draft.media_dir_default} disabled={pending} onMoved={media_dir => state.acceptFolder({ media_dir })} />
    </div>
    <div className="settings-section">
      <label className="field"><span id="settingsDownloadFormat" className="lbl">{t("download_default")}</span><select name="export_format" aria-labelledby="settingsDownloadFormat" aria-describedby="settingsDownloadHint" value={draft.export_format} onChange={event => change({ export_format: event.target.value as Settings["export_format"] })}>
        {!formats.includes(draft.export_format) && <option disabled value={draft.export_format}>{formatLabel(draft.export_format)} · {t("audio_export_format_unavailable")}</option>}
        {formats.map(format => <option key={format} value={format}>{formatLabel(format)}</option>)}
      </select><span id="settingsDownloadHint" className="small">{t("download_default_hint")}</span></label>
    </div>
  </>;
}
