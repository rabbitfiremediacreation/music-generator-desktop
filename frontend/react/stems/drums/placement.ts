import { defaultTrack, type Track } from "../../../stems";
import type { DrumResult } from "./DrumResynth";

/**
 * Put a rendered drum layer into the mix: editing or replacing makes the track
 * play the layer, layering adds the layer as a new track next to the source.
 */
export function placeDrumLayer(tracks: readonly Track[], role: string, { layer, blend, editing }: DrumResult): Track[] {
  if (editing || blend === "replace") {
    return tracks.map(track => track.role === role ? { ...track, replacement: layer.role } : track);
  }
  return [...tracks, { ...defaultTrack(layer.role), name: layer.name.slice(0, 80) }];
}

/**
 * The audio a drum dialog opens for `track`: the layer it plays when that layer carries a
 * drum session, otherwise the drum stem (or its repaired replacement); other tracks get none.
 */
export function drumTarget(track: Track, sessions: ReadonlySet<string>) {
  const role = track.replacement ?? track.role;
  if (sessions.has(role)) return { role, editing: true };
  return track.role === "drums" ? { role, editing: false } : undefined;
}
