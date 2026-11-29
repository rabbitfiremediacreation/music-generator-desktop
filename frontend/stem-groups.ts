import rolesByGroup from "../models/stem-track-groups.json";
import type { StemMix } from "./stems";

export const trackGroups = ["drums", "bass", "lead", "harmony", "vocals", "fx"] as const;
export type TrackGroup = typeof trackGroups[number];

const byRole = new Map(trackGroups.flatMap(group => rolesByGroup[group].map(role => [role, group] as const)));

export function trackGroup(role: string): TrackGroup {
  return byRole.get(role) ?? "fx";
}

export function sortTrackGroups(mix: StemMix): StemMix {
  return { ...mix, tracks: [...mix.tracks].sort((a, b) => trackGroups.indexOf(trackGroup(a.role)) - trackGroups.indexOf(trackGroup(b.role))) };
}
