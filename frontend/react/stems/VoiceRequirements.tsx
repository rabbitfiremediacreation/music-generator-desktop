import type { StemVoices } from "../../stems";
import { stemApi } from "../../stems";
import { useI18n } from "../i18n";
import { ModelDownloadProgress } from "../models/ModelDownloadProgress";
import type { StemVoiceLibrary } from "./useStemVoices";

const baseTransfer = "rvc-base";

/** What has to be installed before the first conversion. */
export function VoiceRequirements({ library, voices, onOpenEngines }: {
  library: StemVoiceLibrary; voices: StemVoices; onOpenEngines?: () => void;
}) {
  const { t, language } = useI18n();
  if (!voices.engine_ready) return <div role="status">
    <p className="small">{t("stem_voice_engine")}</p>
    {onOpenEngines && <button type="button" className="sek mini" onClick={onOpenEngines}>{t("settings_page_engines")}</button>}
  </div>;
  if (voices.base_installed) return null;
  const loading = library.installBase.isPending || voices.base_installing;
  const size = new Intl.NumberFormat(language, { maximumFractionDigits: 0 }).format(voices.base_bytes / 1024 ** 2);
  return <>
    <p className="small">{t("stem_voice_base_hint")}</p>
    <div className="stem-row">
      <button type="button" className="aktion" disabled={loading} onClick={() => library.installBase.mutate()}>
        {t("stem_voice_base_load")} ({size} MiB)</button>
      {loading && <button type="button" className="sek" onClick={() => void stemApi.pause(baseTransfer)}>{t("cancel")}</button>}
    </div>
    <ModelDownloadProgress busy={loading} source="voice-base-progress" label={t("stem_voice_base_load")} />
  </>;
}
