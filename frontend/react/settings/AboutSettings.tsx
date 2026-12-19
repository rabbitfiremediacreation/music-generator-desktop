import { useIsMutating, useMutation, useQueryClient } from "@tanstack/react-query";
import { openUrl } from "@tauri-apps/plugin-opener";
import { backend } from "../../backend";
import { AceMusicCredits } from "../../flash/AceMusicLink";
import type { InstalledBuild, UpdateStream } from "../../types";
import { useI18n } from "../i18n";
import { updateCheckKey, updateDownloadLabel, updateStatus } from "../updates";
import type { useSettingsDraft } from "./useSettingsDraft";

const streamLabels: Record<UpdateStream, string> = { stable: "Stable", daily: "Daily", develop: "Develop" };

export function AboutSettings({ state, build, onError }: {
  state: ReturnType<typeof useSettingsDraft>;
  build: InstalledBuild;
  onError: (error: unknown) => void;
}) {
  const { t } = useI18n();
  const client = useQueryClient();
  const stream = state.draft?.update_stream ?? build.stream;
  const updating = useIsMutating({ mutationKey: updateCheckKey }) > 0;
  const update = useMutation({ mutationKey: updateCheckKey, mutationFn: (selected: UpdateStream) => backend.checkUpdate(selected), retry: false, networkMode: "always" });
  const result = update.data;
  const status = update.isPending ? t("upd_search")
    : update.error ? String(update.error)
    : result ? updateStatus(result, t) : "";
  const url = result?.available ? result.url : undefined;

  return <>
    <div className="settings-section">
      <h4>{t("version")}</h4>
      <p>{build.version} · {streamLabels[build.stream]}</p>
      <div className="field">
        <label htmlFor="updateStream" className="lbl">{t("upd_stream")}</label>
        <select id="updateStream" value={stream} aria-describedby="updateStreamHint" onChange={event => {
          update.reset();
          state.change({ update_stream: event.target.value as UpdateStream });
        }}>
          {Object.entries(streamLabels).map(([value, label]) => <option key={value} value={value}>{label}</option>)}
        </select>
        <span id="updateStreamHint" className="small">{t(`upd_stream_${stream}`)}</span>
      </div>
      <div className="upd-row">
        <button type="button" className="sek" disabled={updating} onClick={() => {
          if (!client.isMutating({ mutationKey: updateCheckKey })) update.mutate(stream);
        }}>{t("upd_check")}</button>
        <span className="small" role="status">{status}</span>
        {result && url && <button type="button" className="aktion" onClick={() => void openUrl(url).catch(onError)}>{updateDownloadLabel(result, t)}</button>}
      </div>
    </div>
    <div className="settings-section">
      <h4>GitHub</h4>
      <p className="small">{t("github_info")}</p>
      <button type="button" className="sek settings-link-button" onClick={() => void openUrl("https://github.com/rabbitfiremediacreation/music-generator-desktop").catch(onError)}>{t("github")}<span aria-hidden="true">↗</span></button>
    </div>
    <AceMusicCredits />
  </>;
}
