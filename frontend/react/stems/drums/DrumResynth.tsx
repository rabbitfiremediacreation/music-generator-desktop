import { useMemo, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { drumApi, type DrumBlend, type DrumHit, type DrumSession } from "../../../drums";
import { stemApi, stemError, type StemLayer } from "../../../stems";
import { useI18n } from "../../i18n";
import { Dialog } from "../../ui";
import { AuditionLoop } from "../AuditionLoop";
import { useDebounced } from "../useDebounced";
import { DrumDetection } from "./DrumDetection";
import { DrumLanes } from "./DrumLanes";
import { DrumPads } from "./DrumPads";
import { clampView, type LaneView } from "./lanes";
import { useDrumSession } from "./useDrumSession";
import "../spectral-repair.css";
import "./drums.css";

const windows = [4, 8, 20];
const blends: DrumBlend[] = ["replace", "layer"];

export interface DrumResult { layer: StemLayer; blend: DrumBlend; editing: boolean }

/** Keep the view inside the project; the view slider and window select both route through here. */
function useLaneView(frame: number, frames: number, rate: number) {
  const [view, setView] = useState(() => clampView(frame - 2 * rate, 8 * rate, frames));
  return [view, (first: number, span = view.span) => setView(clampView(first, span, frames))] as const;
}

/**
 * Detect, correct and resynthesize the drums of one mixer track with the built-in sampler,
 * then hand the rendered layer back to replace the track or to add it next to it.
 */
export function DrumResynth({ id, role, name, frame, frames, rate, canAddTrack, onApply, onClose }: {
  id: string; role: string; name: string; frame: number; frames: number; rate: number; canAddTrack: boolean;
  onApply: (result: DrumResult) => void; onClose: () => void;
}) {
  const { t } = useI18n();
  const drums = useDrumSession(id, role);
  const { session, update } = drums;
  const [view, setView] = useLaneView(frame, frames, rate);
  const [working, setWorking] = useState(false);
  const [error, setError] = useState("");
  const shownView = useDebounced(view, 150);
  const source = session?.source_role ?? role;
  const preview = useQuery({
    queryKey: ["stem-spectral-preview", id, source, shownView.first, shownView.first + shownView.span],
    queryFn: () => stemApi.spectralPreview(id, source, shownView.first, shownView.first + shownView.span),
    enabled: Boolean(session), networkMode: "always", retry: false, staleTime: Infinity,
  });
  const audition = useDebounced(useMemo(() => session && !drums.detecting ? { session, view } : undefined,
    [session, view, drums.detecting]), 300);
  const load = useMemo(() => audition && (() =>
    drumApi.audition(id, audition.session, audition.view.first, audition.view.first + audition.view.span)), [audition, id]);
  const busy = working || !session;

  const setHits = (hits: DrumHit[]) => update(current => ({ ...current, hits }));
  const change = (patch: Partial<DrumSession>) => update(current => ({ ...current, ...patch }));

  async function act(task: () => Promise<void>) {
    setError("");
    try { await task(); } catch (cause) { setError(stemError(cause, t)); }
  }

  const importMidi = () => act(async () => {
    const hits = await drumApi.importMidi(id, t("drum_midi_import"));
    if (hits) setHits(hits);
  });

  const exportMidi = () => act(async () => { if (session) await drumApi.exportMidi(t("drum_midi_export"), session.hits); });

  const apply = () => act(async () => {
    if (!session) return;
    setWorking(true);
    try {
      onApply({ layer: await drumApi.apply(id, session), blend: session.blend, editing: drums.editing });
    } finally { setWorking(false); }
  });

  const title = t(drums.editing ? "drum_edit" : "drum_resynth");
  const loadError = drums.error ? stemError(drums.error, t) : "";
  return <Dialog open title={title} onClose={onClose} busy={working} className="spectral-repair drum-resynth">
    <div className="spectral-heading"><h3>{title}</h3><span>{name}</span></div>
    <p className="small">{t("drum_hint")}</p>
    {session && <DrumDetection detection={session.detection} detecting={drums.detecting} disabled={busy}
      onChange={drums.setSensitivity} />}
    <div className="spectral-view-controls">
      <label className="field drum-scroll">{t("stem_spectral_view")} · {(view.first / rate).toFixed(1)} s
        <input type="range" min={0} max={Math.max(0, frames - view.span)} step={Math.round(rate / 10)} value={view.first}
          disabled={busy} onChange={event => setView(Number(event.target.value))} />
      </label>
      <label className="field">{t("stem_spectral_duration")}
        <select value={Math.round(view.span / rate)} disabled={busy}
          onChange={event => setView(view.first + view.span / 2 - Number(event.target.value) * rate / 2, Number(event.target.value) * rate)}>
          {windows.map(seconds => <option key={seconds} value={seconds}>{seconds} s</option>)}
        </select>
      </label>
      <button type="button" className="sek mini" disabled={busy} onClick={() => void importMidi()}>{t("drum_midi_import")}</button>
      <button type="button" className="sek mini" disabled={busy || !session?.hits.length} onClick={() => void exportMidi()}>{t("drum_midi_export")}</button>
    </div>
    <div className="spectral-plot">
      {session
        ? <DrumLanes hits={session.hits} view={view} frames={frames} image={preview.data} disabled={busy} onChange={setHits} />
        : <p className="small" role="status">{loadError || t("stem_preparing")}</p>}
      <p className="small">{session?.hits.length ?? 0} {t("drum_hits")} · {t("drum_lanes_hint")}</p>
    </div>
    {session && <DrumPads kit={session.kit} kits={drums.kits} disabled={busy} onChange={kit => change({ kit })} />}
    {session && <div className="spectral-selection-controls">
      <label className="field">{t("drum_output")}
        <input type="number" min={-24} max={12} step={.5} value={session.output_db} disabled={busy}
          onChange={event => change({ output_db: Math.max(-24, Math.min(12, Number(event.target.value))) })} />
      </label>
      <label className="field">{t("drum_offset")}
        <input type="number" min={-50} max={50} step={1} value={session.offset_ms} disabled={busy}
          onChange={event => change({ offset_ms: Math.max(-50, Math.min(50, Number(event.target.value))) })} />
      </label>
      <label className="field">{t("drum_blend")}
        <select value={session.blend} disabled={busy || drums.editing} onChange={event => change({ blend: event.target.value as DrumBlend })}>
          {blends.map(blend => <option key={blend} value={blend} disabled={blend === "layer" && !canAddTrack}>
            {t(`drum_blend_${blend}`)}</option>)}
        </select>
      </label>
    </div>}
    {(error || (session && loadError)) && <p className="err" role="alert">{error || loadError}</p>}
    <div className="spectral-footer">
      <AuditionLoop rate={rate} load={load} />
      <div className="spectral-actions">
        <button type="button" className="sek" disabled={working} onClick={onClose}>{t("cancel")}</button>
        <button type="button" className="aktion" disabled={busy || drums.detecting || !session?.hits.length} onClick={() => void apply()}>
          {t(working ? "drum_working" : drums.editing ? "drum_update" : `drum_blend_${session?.blend ?? "replace"}`)}
        </button>
      </div>
    </div>
  </Dialog>;
}
