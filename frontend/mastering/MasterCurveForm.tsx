import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useEffect, useEffectEvent, useState } from "react";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { songLabel } from "../song-result";
import type { Song } from "../types";
import { MasterCurveSongs } from "./MasterCurveSongs";
import { curvesQuery } from "./curves";
import { MAX_CURVE_SONGS, type CurveProgress, type MasterCurve } from "./types";

/** A song the new curve will come from. The interface knows the name of a file, never its path. */
interface Source { id: string; label: string; kind: "song" | "file" }

/** Choose songs from the library and files, then compute their curve. Leaving the dialog stops the measurement. */
export function MasterCurveForm({ song, disabled, onCreated }: { song: Song; disabled: boolean; onCreated: (curve: MasterCurve) => void }) {
  const { t, language } = useI18n(), client = useQueryClient();
  const [name, setName] = useState(""), [sources, setSources] = useState<Source[]>([]);
  const [progress, setProgress] = useState<CurveProgress | null>(null);
  const add = (added: Source[]) => setSources(current => [...current, ...added]);
  const drop = (id: string) => setSources(current => current.filter(source => source.id !== id));
  const ids = (kind: Source["kind"]) => sources.filter(source => source.kind === kind).map(source => source.id);
  const pick = useMutation({
    mutationFn: () => backend.pickMasterCurveFiles(t("master_curve_files")),
    onSuccess: files => add(files.map(file => ({ id: file.id, label: file.name, kind: "file" }))),
  });
  const compute = useMutation({
    mutationFn: () => backend.createMasterCurve(name, ids("song"), ids("file"), setProgress),
    onMutate: () => setProgress(null),
    onSuccess: async curve => {
      await client.invalidateQueries({ queryKey: curvesQuery().queryKey });
      setName("");
      setSources([]);
      onCreated(curve);
    },
  });
  const cancel = () => void backend.cancelMasterCurve().catch(() => {});
  const leave = useEffectEvent(() => { if (compute.isPending) cancel(); });
  useEffect(() => () => leave(), []);
  const number = (value: number) => value.toLocaleString(language);
  const cancelled = compute.error?.message === "Operation cancelled";
  return <fieldset className="master-curve-form" disabled={disabled}>
    <legend className="lbl">{t("master_curve_new")}</legend>
    <input aria-label={t("master_curve_label")} placeholder={t("master_curve_label")} value={name} maxLength={60} disabled={compute.isPending}
      onChange={event => setName(event.currentTarget.value)} />
    {!compute.isPending && <>
      <MasterCurveSongs first={song} chosen={ids("song")} onAdd={item => add([{ id: item.id, label: songLabel(item), kind: "song" }])} onDrop={drop} />
      <div><button type="button" className="sek" disabled={pick.isPending} onClick={() => pick.mutate()}>{t("master_curve_files")}</button></div>
    </>}
    {sources.length > 0 && <ul className="master-curve-list">
      {sources.map(source => <li key={source.id}>
        <span>{source.label}</span>
        <button type="button" className="sek" disabled={compute.isPending} aria-label={`${t("master_curve_delete")}: ${source.label}`} onClick={() => drop(source.id)}>✕</button>
      </li>)}
    </ul>}
    <span className="small">{t("master_curve_chosen", number(sources.length), number(MAX_CURVE_SONGS))}</span>
    {compute.isPending && progress && <>
      <span className="small" role="status">{t("master_curve_progress", number(progress.done + 1), number(progress.total))}</span>
      <progress max={progress.total} value={progress.done} aria-label={t("master_curve_compute")} />
    </>}
    {pick.error && <ErrorState error={pick.error} />}
    {compute.error && !cancelled && <ErrorState error={compute.error} />}
    <div>{compute.isPending
      ? <button type="button" className="sek" onClick={cancel}>{t("cancel")}</button>
      : <button type="button" className="aktion" disabled={!name.trim() || !sources.length || sources.length > MAX_CURVE_SONGS} onClick={() => compute.mutate()}>{t("master_curve_compute")}</button>}</div>
  </fieldset>;
}
