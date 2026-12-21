import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useEffect, useEffectEvent, useRef, useState } from "react";
import { backend } from "../backend";
import { curvesQuery } from "./curves";
import type { CurveProgress, MasterCurve } from "./types";

/** Every measurement gets its own, ever growing number, for the same reasons as a preview, see `MasterPreview`. */
let requests = Date.now();

/** What a new curve comes from. Files are named by the keys that the dialog of the system gave them. */
export interface CurveDraft { name: string; songs: string[]; files: string[] }
export type CurveMeasurement = ReturnType<typeof useCurveMeasurement>;

/** Computes one curve at a time and reports it to `onCreated`. Leaving the dialog stops the measurement. */
export function useCurveMeasurement(onCreated: (curve: MasterCurve) => void) {
  const client = useQueryClient(), request = useRef(0), [progress, setProgress] = useState<CurveProgress | null>(null);
  const compute = useMutation({
    mutationFn: ({ name, songs, files }: CurveDraft) => backend.createMasterCurve(name, songs, files, request.current = ++requests, setProgress),
    onMutate: () => setProgress(null),
    onSuccess: async curve => {
      await client.invalidateQueries({ queryKey: curvesQuery().queryKey });
      onCreated(curve);
    },
  });
  const cancel = () => void backend.cancelMasterCurve(request.current).catch(() => {});
  const leave = useEffectEvent(() => { if (compute.isPending) cancel(); });
  useEffect(() => () => leave(), []);
  return { compute, progress, cancel };
}
