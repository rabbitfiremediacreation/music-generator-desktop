import type { TrackEffect } from "../../mastering/effect/types";
import { useI18n } from "../i18n";

/** The VST 3 effect at the start of a channel. `problem` is the key of the reason why it cannot be changed. */
export function TrackEffectSlot({ name, effect, problem, onEdit }: { name: string; effect?: TrackEffect; problem?: string; onEdit: () => void }) {
  const { t } = useI18n(), label = effect?.name ?? t("master_effect_none");
  return <div className="mixer-track-effect">
    <button type="button" className="sek mini" data-active={effect !== undefined} title={label}
      aria-label={`${name} · ${t("master_effect")}: ${label}`} onClick={onEdit}><span>VST3</span> {label}</button>
    {problem && <p role="note">{t(problem)}</p>}
  </div>;
}
