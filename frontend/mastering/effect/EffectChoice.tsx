import type { ReactNode } from "react";
import { useI18n } from "../../react/i18n";
import { ErrorState } from "../../react/ui";
import { BrokenEffects } from "./BrokenEffects";
import { sameEffect, type MasterEffect } from "./types";
import type { useEffectHost } from "./useEffectHost";
import { useEffectList } from "./useEffectList";
import "./effect.css";

interface Props {
  effect: MasterEffect | null; pick: (effect: MasterEffect | null) => void;
  host: ReturnType<typeof useEffectHost>; disabled: boolean; errors: unknown[];
  /** The key of the text for an open window. */
  opened: string;
  info?: ReactNode; children?: ReactNode;
}

/**
 * Choose at most one VST 3 effect, for a master or a track. Nothing is searched or loaded without a click. `children`
 * are the actions for the chosen effect.
 */
export function EffectChoice({ effect, pick, host, disabled, errors, opened, info, children }: Props) {
  const { t } = useI18n(), { enabled, list, has } = useEffectList(), { phase, percent } = host;
  const found = list?.effects ?? [], locked = disabled || phase !== null;
  const known = effect !== null && has(effect);
  const hasPicker = Boolean(list?.searched || effect);
  const searchLabel = t(list?.searched ? "master_effect_search_again" : "master_effect_search");
  const choices = effect && !known ? [effect, ...found] : found;
  const label = (item: MasterEffect) => item === effect && list && !known ? `${item.name} (${t("master_effect_not_found")})` : [item.name, item.vendor].filter(Boolean).join(" · ");
  const select = (index: number) => {
    const next = choices[index];
    pick(next ? { bundle: next.bundle, class_id: next.class_id, name: next.name, vendor: next.vendor } : null);
  };

  return <fieldset className="master-effect">
    <legend className="lbl"><span className="master-style-label">{t("master_effect")} <strong className="labs-badge">LABS</strong>{info}</span></legend>
    {(hasPicker || (enabled && phase === null)) && <div className="master-effect-picker">
      {hasPicker && <select aria-label={t("master_effect")} data-active={known || undefined} disabled={locked}
        value={effect ? choices.findIndex(item => sameEffect(item, effect)) : -1} onChange={event => select(Number(event.target.value))}>
        <option value={-1}>{t("master_effect_none")}</option>
        {choices.map((item, index) => <option key={`${item.bundle}/${item.class_id}`} value={index}>{label(item)}</option>)}
      </select>}
      {enabled && <button type="button" className={hasPicker ? "sek master-effect-rescan" : "sek"}
        aria-label={hasPicker ? searchLabel : undefined} title={hasPicker ? searchLabel : undefined}
        disabled={locked} onClick={() => void host.search()}>
        {hasPicker ? <span aria-hidden="true">↻</span> : searchLabel}
      </button>}
    </div>}
    {children}
    {enabled && phase !== null && <div className="master-effect-status">
      <span className="small" role="status">{t(phase === "open" ? opened : `master_effect_${phase}`)}</span>
      {phase === "rendering" && <progress max={100} value={percent} aria-label={t("master_effect_rendering")} />}
      <button type="button" className="sek" onClick={host.stop}>{t(phase === "open" ? "master_effect_close" : "cancel")}</button>
    </div>}
    {host.silent && phase === "open" && <p className="small">⚠ {t("master_effect_silent")}</p>}
    {!enabled && <p className="small">{t("effect_disabled")}</p>}
    {list?.searched && !found.length && <p className="small">{t("master_effect_empty")}</p>}
    {enabled && list && <BrokenEffects bundles={list.broken} disabled={locked} onCheck={bundle => void host.check(bundle)} />}
    {[host.error, ...errors].map((error, index) => error != null && <ErrorState key={index} error={error} />)}
  </fieldset>;
}
