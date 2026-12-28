import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useEffectEvent, useState } from "react";
import { effectApi, trackEffectsQuery } from "../../mastering/effect/api";
import type { TrackEffect } from "../../mastering/effect/types";
import { useEffectList } from "../../mastering/effect/useEffectList";
import type { Track } from "../../stems";
import { playing, trackEffect } from "./track-effects";

/** The track in the effect dialog and the audio role that goes into the effect. */
interface Editing { track: Track; name: string; source: string; applied?: TrackEffect }

/**
 * The VST 3 effects of the tracks in a mixer. A finished effect is the replacement of its track, `play` changes that.
 * `saved` settles once no mix is being saved any more: only then the results that nothing names may go.
 */
export function useTrackEffects(project: string | undefined, play: (role: string, replacement?: string) => void, saved: () => Promise<unknown>) {
  const client = useQueryClient(), wanted = project !== undefined;
  const { enabled, list, error, has } = useEffectList(wanted);
  const query = trackEffectsQuery(project), { data: effects = [] } = useQuery({ ...query, enabled: wanted });
  const [editing, setEditing] = useState<Editing>();
  const of = (track: Track) => trackEffect(track, effects);
  const source = (track: Track) => of(track)?.source ?? track.replacement ?? track.role;

  /** Why the effect of a track cannot be changed at the moment, as the key of a text. */
  function problem(track: Track) {
    const effect = of(track);
    if (!effect) return;
    if (!enabled) return "stem_effect_off";
    if (error) return error.message;
    return list && !has(effect) ? "stem_effect_gone" : undefined;
  }
  /** Let a track play other audio. Its effect is rendered again for it first, and both change together. */
  function replace(track: Track, name: string, source: string) {
    const applied = of(track);
    if (applied) setEditing({ track, name, source, applied });
    else play(track.role, playing(track, source));
  }
  function finish(result: TrackEffect) {
    if (!editing) return;
    client.setQueryData(query.queryKey, (known: TrackEffect[] = []) => [...known, result]);
    play(editing.track.role, result.role);
    setEditing(undefined);
  }
  function remove() {
    if (!editing) return;
    play(editing.track.role, playing(editing.track, editing.source));
    setEditing(undefined);
  }

  const clean = useEffectEvent(() => { if (project) void saved().then(() => effectApi.cleanTracks(project)).catch(() => {}); });
  useEffect(() => () => clean(), []);

  return {
    of, source, problem, replace, finish, remove, editing, offered: list !== undefined,
    /** Whether other audio of this track could go through its effect again. */
    repeatable: (track: Track) => { const effect = of(track); return !effect || has(effect); },
    edit: (track: Track, name: string) => setEditing({ track, name, source: source(track), applied: of(track) }),
    close: () => setEditing(undefined),
  };
}
