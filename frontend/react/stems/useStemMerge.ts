import { useState } from "react";
import { defaultTrack, stemApi, stemError, type StemJob, type StemMix, type Track } from "../../stems";
import { useI18n } from "../i18n";

export type MergeMode = "cleanup" | "merge";

interface Selection {
  mode: MergeMode;
  roles: Set<string>;
  name: string;
}

function quietRoles(job: StemJob | undefined, tracks: Track[]) {
  const project = job?.project;
  if (!project || !Number.isFinite(project.original_peak)) return [];
  const threshold = Math.min(0.001, project.original_peak * 0.01);
  const peaks = new Map(project.roles.map((role, index) => [role, project.track_peaks[index]]));
  return tracks.filter(track => {
    const peak = peaks.get(track.role);
    return track.role !== "residual" && !track.mute && !track.replacement
      && typeof peak === "number" && peak >= 0 && peak <= threshold;
  }).map(track => track.role);
}

export function useStemMerge(job: StemJob | undefined, mix: StemMix, edit: (change: (current: StemMix) => StemMix) => void) {
  const { t } = useI18n();
  const [selection, setSelection] = useState<Selection>();
  const [audition, setAudition] = useState<string>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const selected = mix.tracks.filter(track => selection?.roles.has(track.role));

  function start(mode: MergeMode) {
    setError("");
    setSelection({
      mode,
      roles: new Set(mode === "cleanup" ? quietRoles(job, mix.tracks) : []),
      name: t(mode === "cleanup" ? "stem_cleanup_leftovers" : "stem_merge_default_name"),
    });
  }

  function close() {
    setAudition(undefined);
    setSelection(undefined);
  }

  function toggle(role: string) {
    setSelection(current => {
      if (!current) return;
      const roles = new Set(current.roles);
      if (roles.has(role)) roles.delete(role);
      else roles.add(role);
      return { ...current, roles };
    });
  }

  function selectAll(all: boolean) {
    setSelection(current => current && { ...current, roles: new Set(all ? mix.tracks.map(track => track.role) : []) });
  }

  const canApply = Boolean(selection?.name.trim() && selected.length >= (selection.mode === "cleanup" ? 1 : 2));
  async function apply() {
    if (!job || !selection || busy || !canApply) return;
    setBusy(true);
    setError("");
    setAudition(undefined);
    try {
      const layer = await stemApi.mergeTracks(job.id, selection.name.trim(), selected.map(track => track.replacement ?? track.role));
      const track = { ...defaultTrack(layer.role), name: layer.name, mute: selected.every(input => input.mute) };
      edit(current => {
        const index = current.tracks.findIndex(input => selection.roles.has(input.role));
        const tracks = current.tracks.filter(input => !selection.roles.has(input.role));
        tracks.splice(index < 0 ? tracks.length : index, 0, track);
        return { ...current, tracks };
      });
      close();
      return layer;
    } catch (cause) {
      setError(stemError(cause, t));
    } finally {
      setBusy(false);
    }
  }

  return { selection, count: selected.length, canApply, busy, error, audition, setAudition, start, close, toggle, selectAll, apply,
    rename: (name: string) => setSelection(current => current && { ...current, name }) };
}
