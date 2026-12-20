import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { audioFormats, type AudioFormat } from "../../audio-formats";
import { backend } from "../../backend";
import { DownloadFormatMenu } from "../../DownloadFormatMenu";
import { GenerationProgress } from "../../GenerationActivity";
import { exportScoreMidi, exportSong } from "../../exports";
import { progressText } from "../../progress";
import { songErrorKey } from "../../song-errors";
import { songModel } from "../../song-model";
import { audioTime, songDuration, songDurationWarning, songLabel, songMachineGeneratedBy } from "../../song-result";
import { songOrigin } from "../../song-origin";
import { songUsage } from "../../song-usage";
import { FlashModelName } from "../../flash/AceMusicLink";
import { FlashLive } from "../../flash/FlashLive";
import { FlashRendering } from "../../flash/FlashRendering";
import { FlashRerenderMenu } from "../../flash/FlashRerenderMenu";
import { flashText } from "../../flash/messages";
import { reusedFlashOptions } from "../../flash/options";
import { flashResult, isFlashSong } from "../../flash/profile";
import { isRendering } from "../../flash/quality";
import { scoreProblem, scoreText } from "../../flash/score-messages";
import { MasterDialog } from "../../mastering/MasterDialog";
import { heardExtension } from "../../mastering/playback";
import { canMaster } from "../../mastering/song";
import type { Folder, JobProgress, ModelSelection, OpenRemix, ReuseSong, Song } from "../../types";
import { invalidateLibrary } from "../data";
import { useGenerationAdmission } from "../generation/admission";
import { useJobProgress } from "../generation/GenerationStatus";
import { useI18n } from "../i18n";
import { usePlayer } from "../player";
import type { StemStudioRequest } from "../stems/StemStudio";
import { SongArtwork } from "./SongArtwork";
import { useSongCoverAction, type CoverModel } from "./useSongCoverAction";
import { SongActionMenu } from "./SongActionMenu";
import { SongDetails, type SongPane } from "./SongDetails";
import { SongIcon } from "./SongIcon";
import { type SongExportFormat, SongOriginBadges, SongUsageBadges, SongUsageDialog } from "./SongUsage";
import "./song-row.css";

interface Props {
  song: Song; folders: Folder[]; selection: ModelSelection | null; onReuse: ReuseSong; onRemix?: OpenRemix;
  armed: boolean; onArm: () => boolean; onDisarm: () => void; onError: (error: unknown) => void; newGroup: boolean; exportFormats: AudioFormat[];
  queueProgress?: JobProgress | null; onStems?: (request: StemStudioRequest) => void; coverModel?: CoverModel; onSeparationModels?: () => void;
  onOpenEngines?: () => void;
}

export function SongRow({ song, folders, selection, onReuse, onRemix, armed, onArm, onDisarm, onError, newGroup, exportFormats, queueProgress, onStems, coverModel, onSeparationModels, onOpenEngines }: Props) {
  const { t, language } = useI18n(), client = useQueryClient(), player = usePlayer(), admission = useGenerationAdmission();
  const publicDisclosureId = useId(), panelId = useId();
  const expanded = player.selectedSongId === song.id;
  const [pane, setPane] = useState<SongPane>(null);
  const toggleDetails = () => {
    setPane(null);
    player.selectSong(expanded ? null : song.id);
  };
  const panel = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (expanded && pane) panel.current?.scrollIntoView?.({ block: "nearest" });
  }, [expanded, pane]);
  /** Focus the first choice, or the button above when no choice is known yet. */
  function showVersion() {
    flushSync(() => { player.selectSong(song.id); setPane("version"); });
    const choice = panel.current?.querySelector<HTMLElement>(".flash-versions input:checked")
      ?? panel.current?.querySelector<HTMLElement>('[data-pane="version"]');
    choice?.focus({ preventScroll: true });
    choice?.closest("fieldset")?.scrollIntoView?.({ block: "nearest" });
  }
  const [editing, setEditing] = useState(false), [title, setTitle] = useState("");
  const [dragAllowed, setDragAllowed] = useState(true);
  const [dialog, setDialog] = useState<SongExportFormat | "terms" | null>(null);
  const [mastering, setMastering] = useState(false);
  const edit = useRef<HTMLInputElement>(null);
  const progress = useJobProgress(song.id, queueProgress);
  const change = useMutation({ mutationFn: (action: () => Promise<unknown>) => action(), onSuccess: () => invalidateLibrary(client), onError });
  const cover = useSongCoverAction(song, coverModel);
  const midi = song.output_kind === "midi", flash = isFlashSong(song);
  const audioExtension = audioFormats[exportFormats[0] ?? "wav"].extension ?? heardExtension(song);
  const audioFormat = audioExtension?.toUpperCase() || t("download_original");
  const canCancel = song.status === "queued" || song.status === "running";
  useEffect(() => { if (editing) { edit.current?.focus(); edit.current?.select(); } }, [editing]);
  const commit = () => {
    setEditing(false);
    if (title.trim() !== (song.title || "")) change.mutate(() => backend.patch(song.id, { title: title.trim() }));
  };
  const more = async (retry=false) => {
    try {
      const params = song.params as typeof song.params & { use_cot_caption?: boolean };
      const generation = {...params,title:song.title||"",folder_id:song.folder_id};
      if (!retry) {
        const capabilities = params.generation_profile?.capabilities;
        generation.model_selection = params.model_selection ?? selection ?? undefined;
        if (midi) generation.prompt = params.prompt || params.caption || song.caption;
        if (midi || capabilities?.prompt === false || params.bars !== undefined) delete generation.caption;
        const instrumental = generation.model_selection?.provider === "yue2" || flash || params.remix
          ? params.instrumental === true || song.lyrics === "[Instrumental]"
          : midi || params.bars !== undefined || (capabilities?.instrumental === true && capabilities.lyrics === false);
        if (flash) generation.flash = reusedFlashOptions(song);
        Object.assign(generation, { instrumental, keep_caption: params.use_cot_caption !== true, seed: -1, variants: 1, group_id: song.group_id });
      }
      await admission.start(generation,retry?song.id:undefined);
    } catch(error){onError(error);}
  };
  const meta = song.result_meta ?? {}, duration = songDuration(song), warning = songDurationWarning(song);
  const durationText = duration && (song.params.bars === undefined ? audioTime(meta.duration_limit ? Math.round(duration) : duration)
    : `${duration.toLocaleString(language, { maximumFractionDigits: 3 })} s`);
  const model = songModel(song).name;
  const summary = [midi ? t("midi_format") : durationText, meta.bpm ? `${meta.bpm} BPM` : null, meta.keyscale, model]
    .filter((part): part is string => typeof part === "string" && !!part);
  const generatedBy = songMachineGeneratedBy(song);
  const canExport = song.status === "done" && !song.audio_missing;
  const score = flash && song.status === "done" && flashResult(song)?.score?.trim() ? scoreText(language) : null;
  const save = (format: SongExportFormat) => {
    setDialog(null);
    if (format !== "score_midi") return change.mutate(() => exportSong(song, false, format));
    change.mutate(async () => {
      try { await exportScoreMidi(song); }
      catch (error) { throw new Error(scoreProblem(error, language)); }
    });
  };
  const usage = songUsage(song, language, t), origin = songOrigin(song, language, t);
  const label = songLabel(song);
  const current = player.song?.id === song.id;

  return <article className={`song${current ? " playing" : ""}${expanded ? " selected" : ""}${newGroup ? " new-group" : ""}`} data-id={song.id}
    data-flash={flash && song.status === "done" || undefined} aria-label={label}
    onClick={event => {
      const target = event.target;
      if (target instanceof Element && event.currentTarget.contains(target) && !target.closest("button,input,a,select,dialog,.song-panel")) toggleDetails();
    }}
    draggable={folders.length > 0 && !editing && dragAllowed}
    onMouseDown={event => setDragAllowed(!(event.target as Element).closest("button,input,a,.song-panel,dialog"))}
    onDragStart={event => { if (!dragAllowed) { event.preventDefault(); return; } event.dataTransfer.setData("text/song", song.id); event.dataTransfer.effectAllowed = "move"; }}>
    <SongArtwork song={song} playing={current && player.playing} onPlay={() => { player.selectSong(song.id); player.play(song); }} />
    <div className="song-heading">
      {editing ? <input ref={edit} className="t-edit" aria-label={t("title")} value={title} onChange={event => setTitle(event.target.value)} onBlur={commit}
        onKeyDown={event => { if (event.key === "Enter") { event.preventDefault(); commit(); } if (event.key === "Escape") { event.preventDefault(); setEditing(false); } }} /> :
        <h3><button type="button" className="t song-title" title={label} aria-controls={panelId} aria-expanded={expanded}
          onClick={toggleDetails}><span className="song-title-label">{label}</span></button></h3>}
      {summary.length > 0 && <div className="song-summary">{summary.map((part, i) => <span key={i} title={part}>{flash && part === model ? <FlashModelName name={part} /> : part}</span>)}</div>}
      <SongUsageBadges usage={usage} hasOutput={song.status === "done"} />
      {origin && <SongOriginBadges origin={origin} hasOutput={song.status === "done"} />}
      {generatedBy && <div className="generated-disclosure" id={publicDisclosureId} role="note"><strong>{t("result_machine_generated", generatedBy)}</strong>{canExport && ` · ${t("result_public_disclosure")}`}</div>}
      {flash && flashResult(song)?.draft && <div className="s">{flashText(language).draft}</div>}
      {song.status === "queued" && <div className="s">{t("waiting")}</div>}
      {song.status === "cancelled" && <div className="s">{t("cancelled")}</div>}
      {song.status === "error" && <div className="s err" title={song.message ?? undefined}>{t("error")} · {t(songErrorKey(song.message || ""))}</div>}
      {song.audio_missing && <div className="s err">{t(midi ? "midi_missing" : "import_audio_missing")}</div>}
      {cover.pending && <span className="small" role="status">{t("desktop_progress_cover_art")}</span>}
      {(expanded || cover.failed) && cover.error && <p className="song-cover-error" role="alert">{t("cover_art_failed")} · {t(cover.error)}</p>}
      {!midi && warning && !song.audio_missing && <div className="s duration-warning" role="note">{t(`duration_${warning.code}`, audioTime(warning.actual_seconds), audioTime(warning.requested_seconds))}</div>}
    </div>
    <div className="actions">
      {song.status === "done" && <button type="button" className={`sek icon song-favorite${song.favorite ? " on" : ""}`} aria-label={t("fav")} title={t("fav")}
        aria-pressed={song.favorite} disabled={change.isPending} onClick={() => change.mutate(() => backend.patch(song.id, { favorite: !song.favorite }))}>{song.favorite ? "★" : "☆"}</button>}
      {(canExport || score) && (midi
        ? <button type="button" className="sek icon download fmt" aria-label={t("midi_export")} title={t("midi_export")} aria-describedby={generatedBy ? publicDisclosureId : undefined}
            disabled={change.isPending} onClick={() => change.mutate(() => exportSong(song))}>MIDI</button>
        : <DownloadFormatMenu formats={canExport ? exportFormats : []} label={t("download")} menuLabel={t("download_format")} originalLabel={t("download_original")} language={language}
            extra={score ? { label: score.midi_menu, hint: score.midi_description, onChoose: () => setDialog("score_midi") } : undefined}
            className="sek icon download fmt" descriptionId={generatedBy ? publicDisclosureId : undefined} disabled={change.isPending} onChoose={setDialog}>
            <SongIcon name="download" />{canExport ? audioFormat : "MIDI"}
          </DownloadFormatMenu>)}
      {flash && <FlashRerenderMenu song={song} onError={onError} onOpenEngines={onOpenEngines} />}
      {canMaster(song) && <button type="button" className={`sek icon download fmt song-master${song.master?.result ? " on" : ""}`} aria-haspopup="dialog" onClick={() => setMastering(true)}
        title={t(song.master?.result ? "master_ready" : "master_start")}>{song.master?.result ? <><SongIcon name="check" />{t("master_master")}</> : t("master_start")}</button>}
      {canCancel && <button type="button" className="sek mini" disabled={change.isPending} onClick={() => change.mutate(() => backend.cancel(song.id))}>{t("cancel")}</button>}
      {["error", "cancelled"].includes(song.status) && <button type="button" className="sek mini" disabled={admission.busy} onClick={() => void more(true)}>{t("retry")}</button>}
      <SongActionMenu song={song} onUsage={() => setDialog("terms")} folders={folders} cover={cover.action} onReuse={onReuse} onVersion={showVersion} onRemix={onRemix} onStems={onStems}
        onRename={() => { setTitle(song.title || ""); setEditing(true); }} onVariant={() => void more()} variantBusy={admission.busy}
        change={change.mutate} busy={change.isPending || cover.pending} armed={armed} onDisarm={onDisarm}
        onDelete={() => { if (onArm()) change.mutate(async () => { await backend.remove(song.id); player.clear(song.id); }); }} />
    </div>
    {song.status === "running" && <GenerationProgress wave={false} className="song-generation-status" progress={progress}
      label={t("desktop_progress_generation")} remainingLabel={t("desktop_progress_remaining")}
      details={progress ? progressText(progress, t) : song.message || t("desktop_progress_generation")} />}
    {flash && <FlashLive song={song} />}
    {song.renditions?.filter(isRendering).map(item => <FlashRendering key={item.id} rendition={item} queueProgress={queueProgress} />)}
    <div ref={panel} id={panelId} className="song-panel" hidden={!expanded} onKeyDown={event => {
      if (event.key !== "Escape" || event.defaultPrevented || !pane) return;
      event.preventDefault();
      event.stopPropagation();
      event.currentTarget.querySelector<HTMLButtonElement>(`[data-pane="${pane}"]`)?.focus();
      setPane(null);
    }}>
      {expanded && <SongDetails song={song} pane={pane} onPane={setPane} onReuse={onReuse} onMaster={() => setMastering(true)} change={change.mutate} />}
    </div>
    {song.status === "done" && <SongUsageDialog usage={usage} origin={origin} action={dialog} label={label} onClose={() => setDialog(null)} onExport={save} />}
    {mastering && <MasterDialog song={song} onClose={() => setMastering(false)} onModels={onSeparationModels} />}
  </article>;
}
