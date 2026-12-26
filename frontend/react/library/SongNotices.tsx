import { flashText } from "../../flash/messages";
import { flashResult, isFlashSong } from "../../flash/profile";
import { songErrorKey } from "../../song-errors";
import { songMachineGeneratedBy } from "../../song-result";
import type { SongOrigin } from "../../song-origin";
import type { SongUsage } from "../../song-usage";
import type { Song } from "../../types";
import { useI18n } from "../i18n";
import { SongOriginBadges, SongUsageBadges } from "./SongUsage";

/** License, origin, disclosure and state of a song. Every song list shows the same notices. */
export function SongNotices({ song, usage, origins, disclosureId }: {
  song: Song; usage: SongUsage; origins: SongOrigin[]; disclosureId?: string;
}) {
  const { t, language } = useI18n();
  const done = song.status === "done";
  const generatedBy = songMachineGeneratedBy(song);
  return <>
    <SongUsageBadges usage={usage} hasOutput={done} />
    {origins.map(origin => <SongOriginBadges key={origin.kind} origin={origin} hasOutput={done} />)}
    {generatedBy && <div className="generated-disclosure" id={disclosureId} role="note"><strong>{t("result_machine_generated", generatedBy)}</strong>{done && !song.audio_missing && ` · ${t("result_public_disclosure")}`}</div>}
    {isFlashSong(song) && flashResult(song)?.draft && <div className="s">{flashText(language).draft}</div>}
    {song.status === "queued" && <div className="s">{t("waiting")}</div>}
    {song.status === "cancelled" && <div className="s">{t("cancelled")}</div>}
    {song.status === "error" && <div className="s err" title={song.message ?? undefined}>{t("error")} · {t(songErrorKey(song.message || ""))}</div>}
    {song.audio_missing && <div className="s err">{t(song.output_kind === "midi" ? "midi_missing" : "import_audio_missing")}</div>}
  </>;
}
