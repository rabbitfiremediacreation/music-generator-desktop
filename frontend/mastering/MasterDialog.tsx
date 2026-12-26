import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { backend } from "../backend";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { useStemCatalog } from "../react/stems/data";
import { Dialog, ErrorState } from "../react/ui";
import { songLabel } from "../song-result";
import type { Song } from "../types";
import { MasterChoice } from "./MasterChoice";
import { MasterCurves } from "./MasterCurves";
import { MasterPercent } from "./MasterPercent";
import { MasterProgress } from "./MasterProgress";
import { MasterResult } from "./MasterResult";
import { MasterStyleChoice } from "./MasterStyleChoice";
import { MasterTikTok } from "./MasterTikTok";
import { MasterTracks } from "./MasterTracks";
import { MasterEffectChoice } from "./effect/MasterEffectChoice";
import { useEffectHost } from "./effect/useEffectHost";
import { useMasterEffect } from "./effect/useMasterEffect";
import { isInstrumental, isMastering } from "./song";
import { useCurveMeasurement } from "./useCurveMeasurement";
import { defaultMasterOptions, MASTER_LOUDNESS, MASTER_MAXIMIZERS, MASTER_PRESETS, MASTER_SPECTRA, type MasterLoudness } from "./types";
import "./mastering.css";

const SEPARATION_MODEL = "htdemucs";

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
  const [chosen, setOptions] = useState(master?.options ?? defaultMasterOptions), models = useStemCatalog();
  const separable = models.data?.models.some(model => model.id === SEPARATION_MODEL && model.status === "ready") ?? false;
  const options = { ...chosen, tracks: chosen.tracks && separable };
  const pending = isMastering(song);
  const effect = useMasterEffect(song), host = useEffectHost(), locked = pending || host.inWindow;
  const measurement = useCurveMeasurement(curve => setOptions(options => ({ ...options, style: null, curve: { id: curve.id } })));
  const run = useMutation({
    mutationFn: async (job: () => Promise<unknown>) => { await job(); },
    onSettled: () => invalidateLibrary(client),
  });
  /** Hands over the values of this click. The mutation itself learns new values only a moment after the button shows them. */
  const start = () => {
    if (pending && master) run.mutate(() => backend.cancelMaster(master.id));
    else if (!measurement.isRunning()) run.mutate(() => backend.startMaster(song.id, options, effect.effect ?? undefined));
  };
  return <Dialog open title={t("master_start")} onClose={onClose} className="master-dialog">
    <h2>{t("master_start")}</h2>
    <p className="small">{songLabel(song)} · {t("master_hint")}</p>
    <MasterChoice layout="cards" legend={t("master_preset")} value={options.preset} disabled={locked}
      options={MASTER_PRESETS.map(preset => ({ value: preset, label: t(`master_${preset}`), hint: t(`master_${preset}_hint`) }))}
      onChange={preset => setOptions({ ...options, preset })} />
    <MasterStyleChoice song={song.id} value={options} disabled={locked} onChange={setOptions} />
    <MasterCurves song={song} disabled={locked || run.isPending} measurement={measurement} />
    {!models.isPending && <MasterTracks song={song} value={options} effect={effect.effect ?? undefined} ready={separable} instrumental={isInstrumental(song)} disabled={locked} onChange={setOptions}
      onModels={onModels && (() => { onClose(); onModels(); })} />}
    <MasterPercent label={t("master_low_end")} hint={t("master_low_end_hint")} value={options.low_end ?? 0} disabled={locked}
      onChange={low_end => setOptions({ ...options, low_end })} />
    <MasterChoice legend={t("master_spectral")} value={options.spectral} disabled={locked} hint={t("master_spectral_hint")}
      options={MASTER_SPECTRA.map(spectral => ({ value: spectral, label: t(`master_${spectral}`) }))}
      onChange={spectral => setOptions({ ...options, spectral })} />
    <MasterChoice legend={t("master_maximizer")} value={options.maximizer} disabled={locked} hint={t(options.loudness === "preset" ? `master_${options.maximizer}_maximizer_hint` : "master_maximizer_target_hint")}
      options={MASTER_MAXIMIZERS.map(maximizer => ({ value: maximizer, label: t(`master_${maximizer}`) }))}
      onChange={maximizer => setOptions({ ...options, maximizer })} />
    <MasterTikTok value={options} disabled={locked} onChange={setOptions} />
    <MasterChoice legend={t("master_loudness")} value={options.loudness} disabled={locked}
      hint={loudnessHint(options.loudness, t)}
      options={MASTER_LOUDNESS.map(loudness => ({ value: loudness, label: t(`master_loudness_${loudness}`) }))}
      onChange={loudness => setOptions({ ...options, loudness })} />
    <MasterEffectChoice song={song} options={options} choice={effect} host={host} disabled={pending} />
    <MasterResult song={song} disabled={pending} />
    {master?.status === "error" && <p className="setup-error" role="alert">{t("master_failed")} {t(master.error ?? "")}</p>}
    {run.error && <ErrorState error={run.error} />}
    {pending && master && <MasterProgress master={master} />}
    <div className="submit">
      <button type="button" className="sek" onClick={onClose}>{t("desktop_close")}</button>
      <button type="button" className={pending ? "sek" : "aktion"} disabled={run.isPending || models.isPending || (!pending && (measurement.measuring || host.inWindow || !effect.ready))} onClick={start}>
        {t(pending ? "cancel" : master?.result ? "master_again" : "master_start")}
      </button>
    </div>
  </Dialog>;
}
