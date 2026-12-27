import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { backend } from "../backend";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { Dialog, ErrorState } from "../react/ui";
import { songLabel } from "../song-result";
import type { Song } from "../types";
import { MasterAdvanced } from "./MasterAdvanced";
import { MasterChoice } from "./MasterChoice";
import { MasterCurves } from "./MasterCurves";
import { MasterCurveProgress } from "./MasterCurveProgress";
import { MasterInfo } from "./MasterInfo";
import { MasterOutputMeter } from "./MasterOutputMeter";
import type { Deck } from "./deck";
import type { PreviewOutput } from "./output-level";
import { MasterPercent } from "./MasterPercent";
import { MasterProgress } from "./MasterProgress";
import { MasterResult } from "./MasterResult";
import { MasterStyleChoice } from "./MasterStyleChoice";
import { MasterTikTok } from "./MasterTikTok";
import { MasterTransients } from "./MasterTransients";
import { MasterTracks } from "./MasterTracks";
import { MasterTreatment } from "./MasterTreatment";
import { MasterFadeOut } from "./MasterFadeOut";
import { MasterDynamicEq } from "./dynamic-eq/MasterDynamicEq";
import { MasterEffectChoice } from "./effect/MasterEffectChoice";
import { useEffectHost } from "./effect/useEffectHost";
import { useLiveInsert } from "./effect/useLiveInsert";
import { useMasterEffect } from "./effect/useMasterEffect";
import { isInstrumental, isMastering } from "./song";
import { useCurveMeasurement } from "./useCurveMeasurement";
import { useSeparable } from "./useSeparable";
import { defaultMasterOptions, MASTER_LOUDNESS, MASTER_MAXIMIZERS, MASTER_PRESETS, MASTER_SPECTRA, type MasterLoudness } from "./types";
import "./mastering.css";

/** What the chosen loudness means. Apple Music gets a note that its value is the app's choice. */
function loudnessHint(loudness: MasterLoudness, t: (key: string) => string) {
  if (loudness === "preset") return t("master_loudness_preset_hint");
  const hint = t("master_loudness_target_hint");
  return loudness === "apple" ? `${hint} ${t("master_loudness_apple_hint")}` : hint;
}

/**
 * Everything about the master of one song. It opens with the values of the last run. A new own curve becomes the choice,
 * so a master waits until the curve is there. A running master can always be stopped.
 */
export function MasterDialog({ song, onClose, onModels }: { song: Song; onClose: () => void; onModels?: () => void }) {
  const { t } = useI18n(), client = useQueryClient(), master = song.master;
  const [chosen, setOptions] = useState(master?.options ?? defaultMasterOptions), tracks = useSeparable(song), { separable } = tracks;
  const [curvesOpen, setCurvesOpen] = useState<boolean | null>(null);
  const [previewSlot, setPreviewSlot] = useState<HTMLDivElement | null>(null);
  const [deck, setDeck] = useState<Deck | null>(null);
  const previewOutput = useRef<PreviewOutput>(null);
  const options = { ...chosen, tracks: chosen.tracks && separable };
  const pending = isMastering(song);
  const effect = useMasterEffect(song), host = useEffectHost(), locked = pending || host.inWindow;
  const insert = useLiveInsert(song.id, deck, effect, locked);
  const measurement = useCurveMeasurement(curve => setOptions(options => ({ ...options, style: null, curve: { id: curve.id } })));
  const run = useMutation({
    mutationFn: async (job: () => Promise<unknown>) => { await job(); },
    onSettled: () => invalidateLibrary(client),
  });
  const remove = useMutation({
    mutationFn: (id: string) => backend.removeMaster(song.id, id),
    onSettled: () => invalidateLibrary(client),
  });
  /** Hands over the values of this click. The mutation itself learns new values only a moment after the button shows them. */
  const start = () => {
    if (pending && master) run.mutate(() => backend.cancelMaster(master.id));
    else if (!measurement.isRunning()) run.mutate(async () => backend.startMaster(song.id, options, await insert.snapshot()));
  };
  return <><Dialog open title={t("master_start")} onClose={onClose} className="master-dialog">
    <header className="master-titlebar">
      <h2 tabIndex={-1}>{t("master_start")}</h2>
      <div className="master-title-preview" ref={setPreviewSlot} />
    </header>
    <p className="small master-style-label">{songLabel(song)} <MasterInfo id="master-dialog-hint" label={t("master_start")} text={t("master_hint")} /></p>
    <div className="master-workspace">
      <div className="master-console">
        <div className="master-console-panel">
          <MasterChoice layout="cards" legend={t("master_preset")} value={options.preset} disabled={locked}
            options={MASTER_PRESETS.map(preset => ({ value: preset, label: t(`master_${preset}`), hint: t(`master_${preset}_hint`) }))}
            onChange={preset => setOptions({ ...options, preset })} />
          <MasterStyleChoice song={song.id} value={options} disabled={locked} onChange={setOptions} onCurves={() => setCurvesOpen(true)} />
          {!curvesOpen && measurement.measuring && <MasterCurveProgress measurement={measurement} />}
          {!tracks.pending && <MasterTracks value={options} ready={separable} disabled={locked} onChange={setOptions}
            onModels={onModels && (() => { onClose(); onModels(); })} />}
        </div>
        <MasterTreatment song={song} value={options} effect={effect.effect ?? undefined} insert={insert}
          instrumental={isInstrumental(song)} disabled={locked} previewSlot={tracks.pending ? null : previewSlot}
          previewOutput={previewOutput} deck={deck} separable={separable} onChange={setOptions} />
        <div className="master-console-output">
          <div className="master-console-panel">
            <MasterPercent card label={t("master_low_end")} hint={t("master_low_end_hint")} value={options.low_end ?? 0} disabled={locked}
              onChange={low_end => setOptions({ ...options, low_end })} />
            <MasterTikTok value={options} disabled={locked} onChange={setOptions} />
          </div>
          <div className="master-console-panel">
            <MasterChoice legend={t("master_spectral")} value={options.spectral} disabled={locked} hint={t("master_spectral_hint")}
              options={MASTER_SPECTRA.map(spectral => ({ value: spectral, label: t(`master_${spectral}`) }))}
              onChange={spectral => setOptions({ ...options, spectral })} />
            <div className="master-console-panel">
              <MasterEffectChoice song={song} options={options} choice={effect} host={host} insert={insert} disabled={pending || run.isPending} />
              <MasterFadeOut song={song} value={options.fade_out} disabled={locked} onChange={fade_out => setOptions({ ...options, fade_out })} />
            </div>
          </div>
          <div className="master-console-panel">
            <MasterChoice legend={t("master_maximizer")} value={options.maximizer} disabled={locked} hint={t(options.loudness === "preset" ? `master_${options.maximizer}_maximizer_hint` : "master_maximizer_target_hint")}
              options={MASTER_MAXIMIZERS.map(maximizer => ({ value: maximizer, label: t(`master_${maximizer}`) }))}
              onChange={maximizer => setOptions({ ...options, maximizer })} />
            <MasterChoice layout="two-column" legend={t("master_loudness")} value={options.loudness} disabled={locked}
              hint={loudnessHint(options.loudness, t)}
              options={MASTER_LOUDNESS.map(loudness => ({ value: loudness, label: t(`master_loudness_${loudness}`) }))}
              onChange={loudness => setOptions({ ...options, loudness })} />
          </div>
        </div>
        <MasterAdvanced active={!!chosen.dynamic_eq || !!chosen.exciter || !!chosen.transients}>
          <MasterDynamicEq song={song} value={options.dynamic_eq} tracks={options.tracks} disabled={locked}
            onChange={dynamic_eq => setOptions(options => ({ ...options, dynamic_eq }))} />
          <MasterPercent card label={t("master_exciter")} hint={t("master_exciter_hint")} value={options.exciter ?? 0} disabled={locked}
            onChange={exciter => setOptions({ ...options, exciter: exciter || undefined })} />
          <MasterTransients value={options.transients} disabled={locked} onChange={transients => setOptions({ ...options, transients })} />
        </MasterAdvanced>
      </div>
      <MasterOutputMeter song={song} preview={previewOutput} />
    </div>
    <MasterResult song={song} onDeck={setDeck} />
    {master?.status === "error" && <p className="setup-error" role="alert">{t("master_failed")} {t(master.error ?? "")}</p>}
    {run.error && <ErrorState error={run.error} />}
    {remove.error && <ErrorState error={remove.error} />}
    {pending && master && <MasterProgress master={master} />}
    <footer className="submit">
      {master?.result && <button type="button" className="sek master-remove" disabled={pending || remove.isPending}
        onClick={() => remove.mutate(master.id)}>{t("master_remove")}</button>}
      <button type="button" className="sek" onClick={onClose}>{t("desktop_close")}</button>
      <button type="button" className={pending ? "sek" : "aktion"} disabled={run.isPending || tracks.pending || (!pending && (measurement.measuring || host.inWindow || insert.loading || !effect.ready))} onClick={start}>
        {t(pending ? "cancel" : master?.result ? "master_again" : "master_start")}
      </button>
    </footer>
  </Dialog>
    {curvesOpen !== null && <MasterCurves song={song} disabled={locked || run.isPending} measurement={measurement}
      open={curvesOpen} onClose={() => setCurvesOpen(false)} />}
  </>;
}
