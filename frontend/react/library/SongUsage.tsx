import { audioFormats, type AudioFormat } from "../../audio-formats";
import { scoreText } from "../../flash/score-messages";
import type { SongUsage } from "../../song-usage";
import { useI18n } from "../i18n";
import { ProfileLink } from "../models/ProfileLink";
import { Dialog } from "../ui";
import "./song-usage-i18n";

export function SongUsageBadges({ usage, hasOutput }: { usage: SongUsage; hasOutput: boolean }) {
  const { t } = useI18n();
  if (!usage.modelLicense && !hasOutput) return null;
  return <div className="song-licenses" role="group" aria-label={t("song_usage_terms")}>
    {usage.modelLicense && <span className="license-badge model-license" title={t("model_weight_license")}>
      <span>{t("song_model_license")}</span> <b>{usage.modelLicense}</b>
    </span>}
    {hasOutput && <span className="license-badge" data-terms={usage.badge} title={usage.text}>{t(usage.badge)}</span>}
    {hasOutput && usage.reference && <span className="license-badge" data-terms="reference" title={t("song_usage_reference")}>{t("song_reference_badge")}</span>}
  </div>;
}

function SongUsageText({ usage }: { usage: SongUsage }) {
  const { t } = useI18n();
  return <div className="song-usage-text">
    <p>{usage.text}</p>
    {usage.reference && <p>{t("song_usage_reference")}</p>}
    {usage.sources.length > 0 && <ul>{usage.sources.map((url, index) => <li key={url}>
      <ProfileLink url={url}>{`${t("song_usage_source")}${usage.sources.length > 1 ? ` ${index + 1}` : ""}`}</ProfileLink>
    </li>)}</ul>}
  </div>;
}

export type SongExportFormat = AudioFormat | "score_midi";

export function SongUsageDialog({ usage, action, label, onClose, onExport }: {
  usage: SongUsage; action: SongExportFormat | "terms" | null; label: string; onClose: () => void; onExport: (format: SongExportFormat) => void;
}) {
  const { t, language } = useI18n();
  const score = scoreText(language);
  const format = action === "terms" ? null : action;
  const title = !format ? t("song_usage_terms") : format === "score_midi" ? score.midi_export : t("song_export_audio");
  return <Dialog open={action !== null} title={title} onClose={onClose} className="song-export-dialog">
    {action !== null && <>
      <h2>{title}</h2>
      <p>{label}{format && <> · {format === "score_midi" ? score.midi_menu : audioFormats[format].label ?? t("download_original")}</>}</p>
      {format === "score_midi" && <p>{score.midi_hint}</p>}
      <SongUsageText usage={usage} />
      <div className="submit">
        <button type="button" className="sek" ref={button => { button?.setAttribute("autofocus", ""); }} onClick={onClose}>{t(format ? "cancel" : "desktop_close")}</button>
        {format && <button type="button" className="aktion" onClick={() => onExport(format)}>{t("song_export_continue")}</button>}
      </div>
    </>}
  </Dialog>;
}
