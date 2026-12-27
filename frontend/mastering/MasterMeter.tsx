import { useSyncExternalStore } from "react";
import { useI18n } from "../react/i18n";

/** Only the meters subscribe to the 25 Hz stream. Knobs and proposals change on user input. */
export function createMasterMeters() {
  let latest: number[] = [];
  const listeners = new Set<() => void>();
  return {
    read: () => latest,
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    update(peaks: number[]) {
      if (!peaks.length && !latest.length) return;
      latest = peaks;
      listeners.forEach(listener => listener());
    },
  };
}

export function MasterMeter({ label, meters, index }: {
  label: string; meters: ReturnType<typeof createMasterMeters>; index: number;
}) {
  const { t } = useI18n();
  const levels = useSyncExternalStore(meters.subscribe, meters.read);
  const left = levels[index] ?? 0, right = levels[index + 1] ?? 0;
  return <div className="master-meter" title={t("stem_meter")}>
    {[{ side: "L", peak: left }, { side: "R", peak: right }].map(({ side, peak }) => {
      const db = peak > 1e-6 ? 20 * Math.log10(peak) : -Infinity;
      const level = Math.min(0, Math.max(-60, db));
      return <meter key={side} aria-label={`${label} · ${side} · ${t("stem_meter")}`}
        aria-valuetext={Number.isFinite(db) ? `${db.toFixed(1)} dBFS` : "−∞ dBFS"}
        min={-60} max={0} value={level} />;
    })}
  </div>;
}
