import { useEffect, useMemo, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { drumApi, drumPads, padIndex, type DrumDetection, type DrumPad, type DrumSession } from "../../../drums";
import { useDebounced } from "../useDebounced";
import { padsAffectedBy, replaceLanes } from "./hits";
import { newSession } from "./kit";

const settleMs = 400;

interface Request { detection: DrumDetection; pads: DrumPad[] }

/**
 * Editable drum session for the audio `role` of project `id`: reopens the session saved
 * beside a resynthesized layer, or starts a fresh one and detects every lane.
 */
export function useDrumSession(id: string, role: string) {
  const kits = useQuery({ queryKey: ["stem-drum-kits"], queryFn: drumApi.kits, networkMode: "always", retry: false });
  const saved = useQuery({
    queryKey: ["stem-drum-session", id, role], queryFn: () => drumApi.session(id, role),
    networkMode: "always", retry: false, staleTime: 0,
  });
  const initial = useMemo(() => saved.data !== undefined && kits.data?.length
    ? saved.data ?? newSession(role, kits.data[0], "replace") : undefined, [saved.data, kits.data, role]);
  const [edited, setEdited] = useState<DrumSession>();
  const [stale, setStale] = useState<DrumPad[]>();
  const [error, setError] = useState<unknown>();
  const session = edited ?? initial;
  const pending = stale ?? (initial && saved.data === null ? [...drumPads] : []);
  const request = useDebounced(session && pending.length
    ? JSON.stringify({ detection: session.detection, pads: pending } satisfies Request) : "", settleMs);

  useEffect(() => {
    if (!request || !initial) return;
    const { detection, pads }: Request = JSON.parse(request);
    let current = true;
    drumApi.detect(id, initial.source_role, detection).then(hits => {
      if (!current) return;
      setEdited(value => {
        const from = value ?? initial;
        return from && { ...from, hits: replaceLanes(from.hits, hits, pads) };
      });
      setStale(value => (value ?? pads).filter(pad => !pads.includes(pad)));
    }, cause => {
      if (!current) return;
      setError(cause);
      setStale([]);
    });
    return () => { current = false; };
  }, [request, id, initial]);

  /** Apply `change` to the current session. */
  function update(change: (session: DrumSession) => DrumSession) {
    setEdited(value => {
      const from = value ?? initial;
      return from && change(from);
    });
  }

  /** Store a lane's sensitivity and queue its dependent lanes for re-detection. */
  function setSensitivity(pad: DrumPad, value: number) {
    update(current => {
      const sensitivity = [...current.detection.sensitivity] as DrumDetection["sensitivity"];
      sensitivity[padIndex(pad)] = value;
      return { ...current, detection: { sensitivity } };
    });
    setStale(value => [...new Set([...(value ?? pending), ...padsAffectedBy(pad)])]);
  }

  return {
    session, kits: kits.data ?? [], editing: Boolean(saved.data), detecting: pending.length > 0,
    error: kits.error ?? saved.error ?? error, update, setSensitivity,
  };
}
