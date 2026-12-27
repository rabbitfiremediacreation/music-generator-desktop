import { useQuery } from "@tanstack/react-query";
import { useId, useState, type RefObject } from "react";
import { createPortal } from "react-dom";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { useSettled } from "../react/useSettled";
import type { Song } from "../types";
import type { MasterEffect } from "./effect/types";
import type { LiveInsert } from "./effect/useLiveInsert";
import { MasterFader } from "./MasterFader";
import { createMasterMeters, MasterMeter } from "./MasterMeter";
import { MasterPreview } from "./MasterPreview";
import type { Deck } from "./deck";
import type { PreviewOutput } from "./output-level";
import { MasterTrackControls } from "./MasterTrackControls";
import { MASTER_TRACKS, type MasterOptions, type MasterTrack, type MasterTrackSettings, type MasterTreatment as Treatment } from "./types";

/** How long the style strength has to rest before the tracks are measured for it. */
const SETTLE_MS = 300;

interface Props {
  song: Song; value: MasterOptions; effect?: MasterEffect; instrumental: boolean; disabled: boolean;
  previewSlot: HTMLElement | null; previewOutput: RefObject<PreviewOutput>; onChange: (options: MasterOptions) => void;
  deck: Deck | null; separable: boolean; insert: LiveInsert;
}

/**
 * Compressor and equalizer per separated track, and how the drums hit. The app proposes them once the song has separated
 * tracks, the listener may change them, and the master keeps what was chosen for the next attempt. The proposal is asked
 * for again whenever track mode opens, a master or separation of the song ends, or the backend keeps or drops separated
 * tracks, which a master of another song may do. It waits until the style strength stops moving. During measurement
 * keep hearing the last valid proposal, but disable its automatic controls until the replacement arrives.
 * Chosen values stay editable in track mode. Stereo mode shows a disabled mixer and requests
 * no proposals. The master ignores tracks that the proposal marks silent.
 */
export function MasterTreatment({ song, value, effect, instrumental, disabled, previewSlot, previewOutput, deck, separable, insert, onChange }: Props) {
  const { t } = useI18n();
  const headingId = useId();
  const chosen = value.treatment ?? {};
  const [meters] = useState(createMasterMeters);
  const [lastProposal, setLastProposal] = useState<Treatment | null>(null);
  const settled = useSettled(value.style_amount, SETTLE_MS);
  const wanted = value.tracks && settled;
  const proposal = useQuery({
    queryKey: ["master-proposal", song.id, song.file, song.master?.id, song.master?.finished_at, song.stem_status, song.stem_project_count, value.preset, value.style, value.curve?.id, value.style_amount],
    queryFn: () => backend.proposeMaster(song.id, value), enabled: wanted, staleTime: 0, retry: false,
  });
  const measuring = value.tracks && (!settled || proposal.isFetching);
  const proposed = !wanted || measuring || proposal.error ? undefined : proposal.data;
  if (proposed !== undefined && proposed !== lastProposal) setLastProposal(proposed);
  const shown = measuring || !value.tracks ? lastProposal : proposed;
  const applicable = value.tracks ? proposed : shown;
  const mixerDisabled = disabled || !value.tracks;
  const tracks = MASTER_TRACKS.filter(track => track !== "vocals" || !instrumental);
  const change = (track: MasterTrack, settings?: MasterTrackSettings) => {
    const treatment = { ...chosen };
    if (settings) treatment[track] = settings; else delete treatment[track];
    onChange({ ...value, treatment });
  };
  return <>
    {(deck || !value.tracks || shown) && previewSlot && createPortal(
      <MasterPreview song={song} deck={deck} separable={separable} proposal={shown ?? undefined} measuring={measuring}
        options={value} effect={effect} insert={insert} disabled={disabled} onPeaks={meters.update} output={previewOutput} />,
      previewSlot,
    )}
    <fieldset className="master-mix" aria-labelledby={headingId} disabled={!value.tracks}>
      <legend className="lbl"><span id={headingId}>{t("master_mix")}</span>
        {measuring && <span className="master-measuring" role="status">{t("master_treatment_measuring")}</span>}
      </legend>
      {proposed === null && <p className="small">{t("master_treatment_waiting")}</p>}
      {value.tracks && !measuring && proposal.error && <ErrorState error={proposal.error} retry={() => void proposal.refetch()} />}
      <div className="master-tracks">
        {tracks.map(track => {
          const label = t(`stem_role_${track}`);
          const peakIndex = MASTER_TRACKS.indexOf(track) * 2;
          const silent = applicable != null && !applicable[track];
          const settings = !silent ? chosen[track] ?? shown?.[track] : undefined;
          return <section key={track} className={`master-channel mixer-channel stem-role-${track}`} aria-label={label}>
            <header className="mixer-strip-header"><strong><span className="mixer-channel-name" title={label}>{label}</span></strong></header>
            <div className="mixer-channel-body">
              {settings ? <MasterTrackControls label={label} settings={settings} manual={Boolean(chosen[track])}
                disabled={mixerDisabled || (measuring && !chosen[track])} shapesHits={track === "drums"} onChange={next => change(track, next)} onReset={() => change(track)} />
                : silent && <p className="small">{label}: {t("master_track_silent")}</p>}
              <div className="master-channel-level">
                <MasterFader label={label} value={value.mix[track]} disabled={mixerDisabled}
                  onChange={gain => onChange({ ...value, mix: { ...value.mix, [track]: gain } })} />
                <MasterMeter label={label} meters={meters} index={peakIndex} />
              </div>
            </div>
          </section>;
        })}
      </div>
    </fieldset>
  </>;
}
