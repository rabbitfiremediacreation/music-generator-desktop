import { exportSong } from "../../exports";
import { ChordSheetButton } from "../../flash/chord-sheet/ChordSheetButton";
import { LeadSheetButton } from "../../flash/lead-sheet/LeadSheetButton";
import { FlashRenditions } from "../../flash/FlashRenditions";
import { FlashSongDetails } from "../../flash/FlashSongDetails";
import { flashText } from "../../flash/messages";
import { flashResult, isFlashSong } from "../../flash/profile";
import { hasSheetScore } from "../../flash/sheet-score";
import { canMakeFlashVersion } from "../../flash/versions";
import { MasterSwitch } from "../../mastering/MasterSwitch";
import { Rerecord, ScoreSource, useTransfer, type SetupRoutes } from "../../rerecord/Rerecord";
import { rerecordText } from "../../rerecord/messages";
import type { ReuseSong, Song } from "../../types";
import { useI18n } from "../i18n";
import { CopyableSongText } from "./CopyableSongText";
import { SongFacts } from "./SongFacts";
import { SongIcon } from "./SongIcon";
import "./song-details.css";

export type SongPane = "version" | "rerecord" | "score" | "lyrics" | "info" | null;

interface Props extends SetupRoutes {
  song: Song; onReuse: ReuseSong; onMaster: () => void;
  pane: SongPane; onPane: (pane: SongPane) => void;
  change: (action: () => Promise<unknown>) => void;
}

export function SongDetails({ song, pane, onPane, onReuse, onMaster, change, ...routes }: Props) {
  const { t, language } = useI18n();
  const audio = song.status === "done" && song.output_kind !== "midi";
  const flash = isFlashSong(song);
  const result = audio && flash ? flashResult(song) : undefined;
  const score = result?.score;
  const sheets = hasSheetScore(song);
  const canVersion = canMakeFlashVersion(song);
  const labels = flashText(language);
  const transfer = useTransfer(song);
  const source = song.params.yue2?.source_song_id;
  const supplied = song.engine === "yue2" || flash;
  const text = supplied ? song.lyrics : song.result_meta?.lyrics;
  const lyrics = audio && song.lyrics !== "[Instrumental]" && typeof text === "string" && text.replace(/\[[^\]]*\]/g, "").trim() ? text.trim() : "";
  const toggle = (target: NonNullable<SongPane>, label: string) =>
    <button type="button" className="sek song-detail-toggle" data-pane={target} aria-expanded={pane === target}
      title={target === "info" ? label : undefined} aria-label={target === "info" ? label : undefined}
      onClick={() => onPane(pane === target ? null : target)}>
      <SongIcon name={target} />{target !== "info" && label}
    </button>;
  return <>
    {audio && !song.audio_missing && <div className="song-detail-actions">
      {result && <FlashRenditions song={song} />}
      <MasterSwitch song={song} />
      <div className="song-detail-buttons">
        {canVersion && toggle("version", labels.new_version)}
        {transfer && toggle("rerecord", rerecordText(language).action(transfer.target.name))}
        {lyrics && toggle("lyrics", t(supplied ? "lyrics" : "show_lyrics"))}
        {score?.trim() && toggle("score", labels.score_group)}
        {sheets && <ChordSheetButton song={song} />}
        {sheets && <LeadSheetButton song={song} />}
        <button type="button" className="sek song-detail-toggle" onClick={onMaster}><SongIcon name="master" />{t("master_start")}</button>
        {result && toggle("info", labels.recording_details)}
      </div>
    </div>}
    {result && <FlashSongDetails song={song} onReuse={onReuse} showVersions={pane === "version"} />}
    {source && <p className="small"><ScoreSource id={source} /></p>}
    {pane === "rerecord" && transfer && <Rerecord transfer={transfer} onReuse={onReuse} {...routes} />}
    {pane === "lyrics" && lyrics && <div className="lyr-wrap">
      <CopyableSongText text={lyrics} label={t("lyrics_copy")} copied={t("lyrics_copied")} />
      <button type="button" className="download mini lyr-dl" title={t("lyrics_dl")} aria-label={t("lyrics_dl")} onClick={() => change(() => exportSong(song, true))}>TXT ↓</button>
    </div>}
    {pane === "score" && score && <div className="flash-score">
      <CopyableSongText text={score} label={labels.score_copy} copied={labels.score_copied} />
    </div>}
    {(!result || pane === "info") && <SongFacts song={song} />}
    {song.status === "done" && Boolean(song.result_meta?.title_generation_error) &&
      <span className="err" title={String(song.result_meta?.title_generation_error)}>{t("title_failed")}</span>}
    {song.stem_project_count && song.stem_status && ["queued", "running", "error"].includes(song.stem_status)
      ? <p className="small">{t("stem_jobs")} · {t(`stem_${song.stem_status}`)}</p> : null}
  </>;
}
