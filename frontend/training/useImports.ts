import { useRef, useState } from "react";
import { useTrainingRefresh } from "./data";

export interface ImportItem { name: string; run: () => Promise<unknown> }
export interface ImportFailure { name: string; error: unknown }
export interface ImportProgress {
  dataset: string; done: number; total: number;
  /** The recording that is copied right now, or null after the last one. */
  current: string | null;
  failures: ImportFailure[];
}

/** Add recordings one after the other. A failed one does not stop the rest. */
export function useImports() {
  const refresh = useTrainingRefresh();
  const cancelled = useRef(false);
  const [progress, setProgress] = useState<ImportProgress | null>(null);

  async function start(dataset: string, items: ImportItem[]) {
    const failures: ImportFailure[] = [];
    cancelled.current = false;
    for (const [done, { name, run }] of items.entries()) {
      if (cancelled.current) break;
      setProgress({ dataset, done, total: items.length, current: name, failures: [...failures] });
      await run().catch((error: unknown) => failures.push({ name, error }));
      await refresh();
    }
    setProgress(failures.length ? { dataset, done: items.length, total: items.length, current: null, failures } : null);
  }

  return { progress, busy: Boolean(progress?.current), start, cancel: () => { cancelled.current = true; } };
}
export type Imports = ReturnType<typeof useImports>;
