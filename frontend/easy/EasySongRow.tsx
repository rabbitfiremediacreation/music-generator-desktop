import { useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { AudioFormat } from "../audio-formats";
import { backend } from "../backend";
import { DownloadFormatMenu } from "../DownloadFormatMenu";
import { exportSong } from "../exports";
import { GenerationProgress } from "../GenerationActivity";
import { progressText } from "../progress";
import { invalidateLibrary } from "../react/data";
import { useGenerationAdmission } from "../react/generation/admission";
import { useJobProgress } from "../react/generation/GenerationStatus";
import { useI18n } from "../react/i18n";
import { SongArtwork } from "../react/library/SongArtwork";
import { SongIcon } from "../react/library/SongIcon";
import { SongNotices } from "../react/library/SongNotices";
import { type SongExportFormat, SongUsageDialog } from "../react/library/SongUsage";
import { usePlayer } from "../react/player";
import { audioTime, songDuration, songLabel } from "../song-result";
import { songOrigins } from "../song-origin";
import { songUsage } from "../song-usage";
import type { JobProgress, Song } from "../types";

/** Play, save and delete a song. Its license stays visible and opens in full before every export. */
export function EasySongRow({ song, formats, queueProgress }: { song: Song; formats: AudioFormat[]; queueProgress?: JobProgress | null }) {
  const { t, language } = useI18n(), client = useQueryClient(), player = usePlayer(), admission = useGenerationAdmission();
  const [dialog, setDialog] = useState<SongExportFormat | "terms" | null>(null);
  const [confirming, setConfirming] = useState(false);
  const progress = useJobProgress(song.id, queueProgress);
  const change = useMutation({ mutationFn: (action: () => Promise<unknown>) => action(), onSuccess: () => invalidateLibrary(client) });
  const label = songLabel(song), duration = songDuration(song), midi = song.output_kind === "midi";
  const done = song.status === "done", waiting = song.status === "queued" || song.status === "running";
  const usage = songUsage(song, language, t), origins = songOrigins(song, language, t);
  function save(format: SongExportFormat) {
    setDialog(null);
    if (format !== "score_midi") change.mutate(() => exportSong(song, false, format));
  }
  function remove() {
    change.mutate(async () => { await backend.remove(song.id); player.clear(song.id); });
  }
  return <article className="song easy-song" aria-label={label}>
    <SongArtwork song={song} playing={player.song?.id === song.id && player.playing} onPlay={() => player.play(song)} />
    <div className="song-heading">
      <h3 className="easy-song-title" title={label}>{label}</h3>
      {done && !midi && duration ? <div className="song-summary"><span>{audioTime(duration)}</span></div> : null}
      <SongNotices song={song} usage={usage} origins={origins} />
      {done && <button type="button" className="easy-terms" onClick={() => setDialog("terms")}>{t("song_usage_terms")}</button>}
    </div>
    <div className="actions">
      {done && !song.audio_missing && (midi
        ? <button type="button" className="sek icon download" disabled={change.isPending} onClick={() => change.mutate(() => exportSong(song))}>MIDI</button>
        : <DownloadFormatMenu formats={formats} label={t("download")} menuLabel={t("download_format")} originalLabel={t("download_original")}
          language={language} className="sek icon download" disabled={change.isPending} onChoose={setDialog}><SongIcon name="download" /></DownloadFormatMenu>)}
      {waiting && <button type="button" className="sek mini" disabled={change.isPending} onClick={() => change.mutate(() => backend.cancel(song.id))}>{t("cancel")}</button>}
      {(song.status === "error" || song.status === "cancelled") &&
        <button type="button" className="sek mini" disabled={admission.busy} onClick={() => change.mutate(() => admission.start({ ...song.params, title: song.title || "", folder_id: song.folder_id }, song.id))}>{t("retry")}</button>}
      {!waiting && <button type="button" className={`sek icon${confirming ? " armed" : ""}`} disabled={change.isPending}
        title={t("del")} aria-label={t(confirming ? "del_q" : "del")}
        onBlur={() => setConfirming(false)} onClick={() => confirming ? remove() : setConfirming(true)}>{confirming ? t("del_q") : <SongIcon name="trash" />}</button>}
    </div>
    {song.status === "running" && <GenerationProgress wave={false} className="song-generation-status" progress={progress}
      label={t("desktop_progress_generation")} remainingLabel={t("desktop_progress_remaining")}
      details={progress ? progressText(progress, t) : song.message || t("desktop_progress_generation")} />}
    {change.error && <p className="setup-error easy-song-error" role="alert">{change.error.message}</p>}
    {done && <SongUsageDialog usage={usage} origins={origins} action={dialog} label={label} onClose={() => setDialog(null)} onExport={save} />}
  </article>;
}
