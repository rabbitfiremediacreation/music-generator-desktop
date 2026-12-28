import type { MasterEffect, TrackEffect } from "../../mastering/effect/types";
import type { Track } from "../../stems";

/** The finished effect a track plays, if it still belongs to it and not to another track of the project. */
export function trackEffect(track: Track, effects: TrackEffect[]) {
  const effect = effects.find(({ role }) => role === track.replacement);
  return effect && (effect.source === track.role || effect.source.startsWith("layer_")) ? effect : undefined;
}

/** The replacement that lets a track play `source`: none for its own audio. */
export const playing = (track: Track, source: string) => source === track.role ? undefined : source;

/** The effect with its settings, without the layer it was rendered into. */
export function effectSettings({ bundle, class_id, name, vendor, state }: TrackEffect): MasterEffect {
  return { bundle, class_id, name, vendor, ...(state && { state }) };
}
