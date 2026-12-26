import type { StemVoiceKind, StemVoices } from "../../stems";
import { stemApi } from "../../stems";
import { useI18n } from "../i18n";
import { ModelDownloadProgress } from "../models/ModelDownloadProgress";
import { installing, type StemVoiceLibrary } from "./useStemVoices";

const transfers: Record<StemVoiceKind, string> = { recording: "soulx-singer", rvc: "rvc-base" };

/** What has to be installed before the first conversion with a voice of this kind. */
export function VoiceRequirements({ library, voices, kind, onOpenEngines }: {
  library: StemVoiceLibrary; voices: StemVoices; kind?: StemVoiceKind; onOpenEngines?: () => void;
}) {
  const { t, language } = useI18n();
  if (!voices.engine_ready) return <div role="status">
    <p className="small">{t("stem_voice_engine")}</p>
    {onOpenEngines && <button type="button" className="sek mini" onClick={onOpenEngines}>{t("settings_page_engines")}</button>}
  </div>;
  if (!kind || voices.models[kind].installed) return null;
  const loading = library.installModel.isPending ? library.installModel.variables : installing(voices);
  const size = new Intl.NumberFormat(language, { maximumFractionDigits: 0 }).format(voices.models[kind].bytes / 1024 ** 2);
  return <>
    <p className="small">{t(kind === "rvc" ? "stem_voice_base_hint" : "stem_voice_singer_hint")}</p>
    {kind === "recording" && <p className="small" role="note"><strong>{t("stem_voice_singer_origin")}</strong></p>}
    <div className="stem-row">
      <button type="button" className="aktion" disabled={!!loading} onClick={() => library.installModel.mutate(kind)}>
        {t("picker_download")} ({size} MiB)</button>
      {loading && <button type="button" className="sek" onClick={() => void stemApi.pause(transfers[loading])}>{t("cancel")}</button>}
    </div>
    <ModelDownloadProgress busy={!!loading} source="voice-model-progress" />
  </>;
}
