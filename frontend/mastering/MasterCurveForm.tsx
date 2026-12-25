import { useMutation } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { LibrarySongs } from "../react/library/LibrarySongs";
import { ErrorState } from "../react/ui";
import { songLabel } from "../song-result";
import type { Song } from "../types";
import { MAX_CURVE_SONGS } from "./types";
import type { CurveMeasurement } from "./useCurveMeasurement";

const SHOWN_SONGS = 8;

/** A song the new curve will come from. The interface knows the name of a file, never its path. */
interface Source { id: string; label: string; kind: "song" | "file" }

/** Tell the app to forget the paths of files that are no longer needed. */
function release(files: string[]) {
  if (files.length) void backend.releaseMasterCurveFiles(files).catch(() => {});
}

/** Choose songs from the library and files, then compute their curve. */
export function MasterCurveForm({ song, disabled, measurement: { start, measuring, error } }: { song: Song; disabled: boolean; measurement: CurveMeasurement }) {
  const { t, language } = useI18n(), open = useRef(false), keys = useRef(new Set<string>());
  const [name, setName] = useState(""), [sources, setSources] = useState<Source[]>([]);
  const add = (added: Source[]) => setSources(current => [...current, ...added]);
  const drop = (id: string) => setSources(current => current.filter(source => source.id !== id));
  const ids = (kind: Source["kind"]) => sources.filter(source => source.kind === kind).map(source => source.id);
  const pick = useMutation({
    mutationFn: () => backend.pickMasterCurveFiles(t("master_curve_files")),
    onSuccess: files => {
      if (!open.current) return release(files.map(file => file.id));
      files.forEach(file => keys.current.add(file.id));
      add(files.map(file => ({ id: file.id, label: file.name, kind: "file" })));
    },
  });
  useEffect(() => {
    const held = keys.current;
    open.current = true;
    return () => { open.current = false; release([...held]); };
  }, []);
  const remove = ({ id, kind }: Source) => {
    drop(id);
    if (kind === "file") { keys.current.delete(id); release([id]); }
  };
  const compute = () => start({ name, songs: ids("song"), files: ids("file") }, () => { keys.current.clear(); setName(""); setSources([]); });
  const number = (value: number) => value.toLocaleString(language);
  const cancelled = error?.message === "Operation cancelled";
  return <fieldset className="master-curve-form" disabled={disabled || measuring}>
    <legend className="lbl">{t("master_curve_new")}</legend>
    <input aria-label={t("master_curve_label")} placeholder={t("master_curve_label")} value={name} maxLength={60} onChange={event => setName(event.currentTarget.value)} />
    <LibrarySongs first={song} shown={SHOWN_SONGS} chosen={ids("song")} onAdd={item => add([{ id: item.id, label: songLabel(item), kind: "song" }])} onDrop={drop} />
    <div><button type="button" className="sek" disabled={pick.isPending} onClick={() => pick.mutate()}>{t("master_curve_files")}</button></div>
    {sources.length > 0 && <ul className="master-curve-list">
      {sources.map(source => <li key={source.id}>
        <span>{source.label}</span>
        <button type="button" className="sek" aria-label={`${t("master_curve_delete")}: ${source.label}`} onClick={() => remove(source)}>✕</button>
      </li>)}
    </ul>}
    <span className="small">{t("master_curve_chosen", number(sources.length), number(MAX_CURVE_SONGS))}</span>
    {pick.error && <ErrorState error={pick.error} />}
    {error && !cancelled && <ErrorState error={error} />}
    <div><button type="button" className="aktion" disabled={!name.trim() || !sources.length || sources.length > MAX_CURVE_SONGS || pick.isPending} onClick={compute}>{t("master_curve_compute")}</button></div>
  </fieldset>;
}
