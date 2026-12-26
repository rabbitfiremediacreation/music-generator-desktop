import { audioFormats, type AudioFormat } from "../../audio-formats";
import { scoreText } from "../../flash/score-messages";
import { FlashModelName } from "../../flash/AceMusicLink";
import { rerecordText } from "../../rerecord/messages";
import type { SongOrigin } from "../../song-origin";
import type { SongUsage } from "../../song-usage";
import { useI18n } from "../i18n";
import { ProfileLink } from "../models/ProfileLink";
import { Dialog } from "../ui";
import "./song-usage-i18n";

/** Link ACE Music for a source made with Flash, as the row of a Flash song does. */
function OriginModel({ origin, name }: { origin: SongOrigin; name: string }) {
  return origin.flash ? <FlashModelName name={name} /> : name;
}

/** How the song uses the other model: it builds on its recording or follows its score. */
function useOriginLabels({ kind }: SongOrigin) {
  const { t, language } = useI18n(), text = rerecordText(language);
  return kind === "score" ? { label: text.score_origin, terms: text.score_terms } : { label: t("song_origin"), terms: t("song_origin_terms") };
}

/** Model, license and terms of the recording a song builds on, short enough for the song row. */
export function SongOriginBadges({ origin, hasOutput }: { origin: SongOrigin; hasOutput: boolean }) {
  const { t } = useI18n(), { label, terms } = useOriginLabels(origin);
  const { usage } = origin;
  return <div className="song-licenses song-origin" role="group" aria-label={label}>
    <span title={terms}>{label}: <OriginModel origin={origin} name={origin.family} /></span>
    {hasOutput && <span className="license-badge" data-terms={usage.badge} title={usage.text}>{t(usage.badge)}</span>}
    {usage.modelLicense && <span className="license-badge" title={t("model_weight_license")}>{usage.modelLicense}</span>}
  </div>;
}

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

function SongUsageText({ usage, reference = false }: { usage: SongUsage; reference?: boolean }) {
  const { t } = useI18n();
  return <div className="song-usage-text">
    <p>{usage.text}</p>
    {reference && <p>{t("song_usage_reference")}</p>}
    {usage.sources.length > 0 && <ul>{usage.sources.map((url, index) => <li key={url}>
      <ProfileLink url={url}>{`${t("song_usage_source")}${usage.sources.length > 1 ? ` ${index + 1}` : ""}`}</ProfileLink>
    </li>)}</ul>}
  </div>;
}

function SongOriginText({ origin }: { origin: SongOrigin }) {
  const { t } = useI18n(), { label, terms } = useOriginLabels(origin);
  return <section aria-label={label}>
    <h3>{label}: <OriginModel origin={origin} name={origin.model} /></h3>
    <p>{terms}</p>
    {origin.usage.modelLicense && <p>{t("song_model_license")}: <b>{origin.usage.modelLicense}</b></p>}
    <SongUsageText usage={origin.usage} />
  </section>;
}

export type SongExportFormat = AudioFormat | "score_midi";

export function SongUsageDialog({ usage, origins, action, label, onClose, onExport }: {
  usage: SongUsage; origins: SongOrigin[]; action: SongExportFormat | "terms" | null; label: string; onClose: () => void; onExport: (format: SongExportFormat) => void;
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
      <SongUsageText usage={usage} reference={usage.reference} />
      {origins.map(origin => <SongOriginText key={origin.kind} origin={origin} />)}
      <div className="submit">
        <button type="button" className="sek" ref={button => { button?.setAttribute("autofocus", ""); }} onClick={onClose}>{t(format ? "cancel" : "desktop_close")}</button>
        {format && <button type="button" className="aktion" onClick={() => onExport(format)}>{t("song_export_continue")}</button>}
      </div>
    </>}
  </Dialog>;
}
