import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { useSettled } from "../react/useSettled";
import type { Song } from "../types";
import { MasterPreview } from "./MasterPreview";
import { MasterTrackControls } from "./MasterTrackControls";
import { MASTER_TRACKS, type MasterOptions, type MasterTrack, type MasterTrackSettings } from "./types";

/** How long the style strength has to rest before the tracks are measured for it. */
const SETTLE_MS = 300;

interface Props { song: Song; value: MasterOptions; instrumental: boolean; disabled: boolean; onChange: (options: MasterOptions) => void }

/**
 * Compressor and equalizer per separated track, and how the drums hit. The app proposes them once the song has separated tracks,
 * the listener may change them, and the master keeps what was chosen for the next attempt. The proposal is
 * checked again whenever the section opens, a master or separation of the song ends, or the backend keeps or drops
 * separated tracks, which a master of another song may do. A track the proposal leaves out is silent: the master
 * ignores its settings, so they are kept but not shown. The preview only lives while the section is open. Every
 * proposal measures all separated tracks again, so it waits until the style strength stops moving. Until then the
 * proposal counts as being measured: proposed tracks and the preview wait for it, chosen tracks stay editable.
 */
export function MasterTreatment({ song, value, instrumental, disabled, onChange }: Props) {
  const { t } = useI18n();
  const chosen = value.treatment ?? {};
  const [open, setOpen] = useState(Object.values(chosen).some(Boolean));
  const settled = useSettled(value.style_amount, SETTLE_MS) === value.style_amount;
  const proposal = useQuery({
    queryKey: ["master-proposal", song.id, song.file, song.master?.id, song.master?.finished_at, song.stem_status, song.stem_project_count, value.preset, value.style, value.style_amount],
    queryFn: () => backend.proposeMaster(song.id, value.preset, value.style, value.style_amount), enabled: open && settled, staleTime: 0, retry: false,
  });
  const proposed = settled ? proposal.data : undefined;
  const tracks = MASTER_TRACKS.filter(track => track !== "vocals" || !instrumental);
  const change = (track: MasterTrack, settings?: MasterTrackSettings) => {
    const treatment = { ...chosen };
    if (settings) treatment[track] = settings; else delete treatment[track];
    onChange({ ...value, treatment });
  };
  const silent = (track: MasterTrack) => proposed != null && !proposed[track];
  const shown = (track: MasterTrack) => silent(track) ? undefined : chosen[track] ?? proposed?.[track];
  return <details className="master-mix" open={open} onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>{t("master_treatment")}</summary>
    <p className="small">{t("master_treatment_hint")}</p>
    {(proposal.isFetching || !settled) && <p className="small">{t("master_treatment_measuring")}</p>}
    {proposed === null && <p className="small">{t("master_treatment_waiting")}</p>}
    {proposal.error && <ErrorState error={proposal.error} retry={() => void proposal.refetch()} />}
    <div className="master-tracks">
      {tracks.map(track => {
        const settings = shown(track);
        if (settings) return <MasterTrackControls key={track} label={t(`stem_role_${track}`)} settings={settings} manual={Boolean(chosen[track])}
          disabled={disabled} shapesHits={track === "drums"} onChange={next => change(track, next)} onReset={() => change(track)} />;
        return proposed && <p key={track} className="small">{t(`stem_role_${track}`)}: {t("master_track_silent")}</p>;
      })}
    </div>
    {open && proposed && <MasterPreview song={song.id} options={value} disabled={disabled} />}
  </details>;
}
