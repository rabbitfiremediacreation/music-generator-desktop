import { useMemo, useSyncExternalStore } from "react";
import { stemRole, type StemMix, type StemProject, type StemSource, type Track } from "../../stems";
import { useI18n } from "../i18n";
import { StereoWaveform } from "./StereoWaveform";
import { Waveform } from "./Waveform";
import type { MixerTransport } from "./useStemTransport";
import { trackGroup, type TrackGroup } from "../../stem-groups";

function timecode(seconds: number) {
  const minutes = Math.floor(seconds / 60);
  return `${String(minutes).padStart(2, "0")}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;
}

function RegionField({ label, frame, rate, update }: { label: string; frame: number; rate: number; update: (frame: number) => void }) {
  const seconds = Number((frame / rate).toFixed(6));
  return <label className="field">{label}
    <input key={frame} type="number" min={0} step="any" defaultValue={seconds} onBlur={event => {
      const raw = event.target.value.trim();
      const value = Number(raw);
      if (raw && Number.isFinite(value)) update(Math.round(value * rate));
      event.target.value = String(seconds);
    }} onKeyDown={event => { if (event.key === "Enter") event.currentTarget.blur(); }} />
  </label>;
}

interface LaneSelection {
  roles: ReadonlySet<string>;
  audition?: string;
  busy: boolean;
  toggle: (role: string) => void;
  play: (role: string) => void;
}

export function MixerTransportPanel({ project, source, mix, transport, change, changeTrack, selection, groups }: {
  project: Pick<StemProject, "rate" | "frames" | "source_start_frame" | "source_frames">;
  source?: StemSource["audio"]; mix: StemMix; transport: MixerTransport;
  change: (patch: Partial<StemMix>) => void;
  changeTrack: (role: string, patch: Partial<Track>) => void;
  selection?: LaneSelection;
  groups?: { expanded: ReadonlySet<TrackGroup>; toggle: (group: TrackGroup) => void };
}) {
  const { t } = useI18n();
  const position = useSyncExternalStore(transport.subscribe, transport.getPosition);
  const { rate, frames } = project;
  const duration = frames / rate;
  const peaks = useMemo(() => {
    if (!source) return [];
    const scale = source.peaks.length / Math.max(source.frames, 1);
    return source.peaks.slice(Math.floor(project.source_start_frame * scale), Math.ceil((project.source_start_frame + project.source_frames) * scale));
  }, [source, project.source_start_frame, project.source_frames]);
  const lanes: { key: string; role: string; asset: string; name: string; track?: Track; group?: TrackGroup }[] = [];
  if (source) lanes.push({ key: "source", role: "original", asset: "original", name: t("stem_original") });
  let lastGroup: TrackGroup | undefined;
  for (const track of mix.tracks) {
    const group = trackGroup(track.role);
    if (groups && group !== lastGroup) {
      lanes.push({ key: `group-${track.role}`, role: "", asset: "", name: t(`stem_group_${group}`), group });
      lastGroup = group;
    }
    if (groups && !selection && !groups.expanded.has(group)) continue;
    lanes.push({
      key: track.role, role: track.role, asset: track.replacement ?? track.role,
      name: track.name === track.role ? stemRole(track.role, t) : track.name,
      track,
    });
  }
  const from = mix.first / frames, to = mix.end / frames;
  return <section className="mixer-transport" aria-label={t("stem_time")}>
    <div className="mixer-timeline" data-selecting={Boolean(selection)} tabIndex={lanes.length > 4 ? 0 : undefined}>
      <div className="mixer-ticks" aria-hidden="true">{Array.from({ length: 10 }, (_, index) =>
        <span key={index} style={{ left: `${index * 100 / 9}%` }}>{timecode(duration * index / 9)}</span>)}</div>
      <div className="mixer-wave-labels" role="list" aria-label={t("stem_waveform_lanes")}>
        {lanes.map(lane => lane.group ? <div key={lane.key} className="mixer-wave-group" role="listitem">
          <span role="heading" aria-level={4}>{!selection && groups ? <button className="mixer-group-toggle" type="button"
            aria-expanded={groups.expanded.has(lane.group)} onClick={() => groups.toggle(lane.group!)}>{lane.name}</button> : lane.name}</span>
        </div> : <div key={lane.key} className={`mixer-wave-label stem-role-${lane.role}`} role="listitem" aria-label={lane.name}
          data-merge-selected={selection?.roles.has(lane.key)}>
          <span className="mixer-wave-name" title={lane.name}>{lane.name}</span>
          {lane.track && selection && <span className="mixer-wave-controls">
            <input type="checkbox" checked={selection.roles.has(lane.role)} disabled={selection.busy}
              title={t("stem_merge_select")} aria-label={`${lane.name} · ${t("stem_merge_select")}`}
              onChange={() => selection.toggle(lane.role)} />
            <button className="sek mini mixer-wave-solo" type="button" aria-pressed={selection.audition === lane.role}
              title={t("stem_merge_audition")} aria-label={`${lane.name} · ${t("stem_merge_audition")}`}
              disabled={selection.busy || !transport.ready || Boolean(transport.missing[lane.asset])}
              onClick={() => selection.play(lane.role)}>S</button>
          </span>}
          {lane.track && !selection && <span className="mixer-wave-controls">
            <button className="sek mini mixer-wave-mute" type="button" aria-pressed={lane.track.mute}
              title={t("stem_wave_mute")} aria-label={`${lane.name} · ${t("stem_wave_mute")}`}
              onClick={() => changeTrack(lane.role, { mute: !lane.track?.mute })}>M</button>
            <button className="sek mini mixer-wave-solo" type="button" aria-pressed={lane.track.solo}
              title={t("stem_wave_solo")} aria-label={`${lane.name} · ${t("stem_wave_solo")}`}
              onClick={() => changeTrack(lane.role, { solo: !lane.track?.solo })}>S</button>
          </span>}
          {transport.waveforms[lane.asset] && <span className="mixer-wave-sides" aria-hidden="true"><span>L</span><span>R</span></span>}
        </div>)}
      </div>
      <div className="mixer-wave">
        {lanes.map(lane => {
          if (lane.group) return <div key={lane.key} className="mixer-wave-group" aria-hidden="true" />;
          const envelope = transport.waveforms[lane.asset];
          return <div key={lane.key} className={`mixer-wave-lane stem-role-${lane.role}`} data-stereo={!!envelope}
            data-merge-selected={selection?.roles.has(lane.key)}>
            {envelope
              ? <StereoWaveform envelope={envelope} from={from} to={to} label={`${lane.name} · ${t("stem_stereo_waveform")}`} />
              : lane.key === "source" && <Waveform peaks={peaks} from={from} to={to} label={t("stem_waveform")} />}
          </div>;
        })}
        <span className="mixer-playhead" aria-hidden="true" style={{ left: `${Math.max(0, Math.min(100, position.frame * 100 / frames))}%` }} />
        <input type="range" className="mixer-seek" aria-label={t("stem_seek")} aria-valuetext={timecode(position.frame / rate)}
          min={0} max={frames} value={position.frame} disabled={!transport.ready}
          onChange={event => transport.seek(Math.max(mix.first, Math.min(mix.end, Number(event.target.value))))} />
      </div>
    </div>
    <div className="mixer-transport-actions">
      <div className="mixer-playback">
        <button type="button" className="mixer-play" aria-label={t(position.playing ? "stem_stop" : "stem_play")} title={t(position.playing ? "stem_stop" : "stem_play")}
          disabled={!transport.ready} onClick={() => transport.play(!position.playing)}>{position.playing ? "Ⅱ" : "▶"}</button>
        <button type="button" aria-label={t("stem_transport_stop")} title={t("stem_transport_stop")} disabled={!transport.ready}
          onClick={() => { transport.play(false); transport.seek(mix.first); }}>■</button>
        <button type="button" aria-label={t("stem_loop")} title={t("stem_loop")} aria-pressed={mix.looping}
          onClick={() => change({ looping: !mix.looping })}>↻</button>
        <span className="mixer-time">{timecode(position.frame / rate)} / {timecode(duration)}</span>
      </div>
      <details className="mixer-region"><summary>{t("stem_transport_range")}</summary>
        <div className="stem-row">
          <RegionField label={t("stem_range_start")} frame={mix.first} rate={rate} update={first => change({ first: Math.max(0, Math.min(mix.end - 1, first)) })} />
          <RegionField label={t("stem_range_end")} frame={mix.end} rate={rate} update={end => change({ end: Math.max(mix.first + 1, Math.min(frames, end)) })} />
          <button type="button" className="sek mini" onClick={() => change({ first: 0, end: frames })}>{t("stem_full")}</button>
        </div>
      </details>
    </div>
  </section>;
}
