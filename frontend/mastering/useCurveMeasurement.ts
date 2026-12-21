import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { backend } from "../backend";
import { curvesQuery } from "./curves";
import type { CurveProgress, MasterCurve } from "./types";

/** Every measurement gets its own, ever growing number, for the same reasons as a preview, see `MasterPreview`. */
let requests = Date.now();

/** What a new curve comes from. Files are named by the keys that the dialog of the system gave them. */
export interface CurveDraft { name: string; songs: string[]; files: string[] }
export type CurveMeasurement = ReturnType<typeof useCurveMeasurement>;

/**
 * Computes one curve at a time and reports it to `onCreated`. Leaving the dialog stops the measurement. `isRunning` is
 * true from the click on, `measuring` only once the interface was drawn again.
 */
export function useCurveMeasurement(onCreated: (curve: MasterCurve) => void) {
  const client = useQueryClient(), running = useRef<number>(null), [progress, setProgress] = useState<CurveProgress | null>(null);
  const compute = useMutation({
    mutationFn: ({ request, name, songs, files }: CurveDraft & { request: number }) => backend.createMasterCurve(name, songs, files, request, setProgress),
    onMutate: () => setProgress(null),
    onSuccess: async curve => {
      await client.invalidateQueries({ queryKey: curvesQuery().queryKey });
      onCreated(curve);
    },
    onSettled: (_curve, _error, { request }) => { if (running.current === request) running.current = null; },
  });
  const isRunning = () => running.current !== null;
  function start(draft: CurveDraft, onSuccess: () => void) {
    if (isRunning()) return;
    running.current = ++requests;
    compute.mutate({ ...draft, request: running.current }, { onSuccess });
  }
  function cancel() {
    if (running.current !== null) void backend.cancelMasterCurve(running.current).catch(() => {});
  }
  useEffect(() => cancel, []);
  return { start, cancel, isRunning, measuring: compute.isPending, error: compute.error, progress };
}
