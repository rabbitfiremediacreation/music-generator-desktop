import { stemRole, type Track } from "../../stems";
import { trackGroup } from "../../stem-groups";
import { useI18n } from "../i18n";

const audioRole = (track: Track) => track.replacement ?? track.role;

/** Audio of the first vocal track, or of any track if the mix has no vocals. */
export function firstVocal(tracks: Track[]) {
  const track = tracks.find(candidate => trackGroup(candidate.role) === "vocals") ?? tracks[0];
  return track ? audioRole(track) : "";
}

export function VocalTrackField({ label, value, tracks, disabled, onChange }: {
  label: string; value: string; tracks: Track[]; disabled?: boolean; onChange: (role: string) => void;
}) {
  const { t } = useI18n();
  return <label className="field">{label}<select value={value} disabled={disabled} onChange={event => onChange(event.target.value)}>
    {tracks.map(track => <option key={track.role} value={audioRole(track)}>
      {track.name === track.role ? stemRole(track.role, t) : track.name}</option>)}
  </select></label>;
}
