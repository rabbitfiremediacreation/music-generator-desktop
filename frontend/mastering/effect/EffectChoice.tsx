import { useI18n } from "../../react/i18n";
import { ErrorState } from "../../react/ui";
import { BrokenEffects } from "./BrokenEffects";
import { sameEffect, type MasterEffect } from "./types";
import type { useEffectHost } from "./useEffectHost";
import { useEffectList } from "./useEffectList";
import "./effect.css";

interface Props {
  effect: MasterEffect | null; pick: (effect: MasterEffect | null) => void; open: (effect: MasterEffect) => void;
  host: ReturnType<typeof useEffectHost>; disabled: boolean; error?: unknown;
  /** Keys of the texts that differ between a master and a track. */
  texts: { hint: string; open: string };
}

/** Choose at most one VST 3 effect and open its window. Nothing is searched or loaded without a click. */
export function EffectChoice({ effect, pick, open, host, disabled, error, texts }: Props) {
  const { t } = useI18n(), { enabled, list, has } = useEffectList(), { phase, percent } = host;
  const found = list?.effects ?? [], locked = disabled || phase !== null;
  const known = effect !== null && has(effect);
  const choices = effect && !known ? [effect, ...found] : found;
  const label = (item: MasterEffect) => item === effect && list && !known ? `${item.name} (${t("master_effect_not_found")})` : [item.name, item.vendor].filter(Boolean).join(" · ");
  const select = (index: number) => {
    const next = choices[index];
    pick(next ? { bundle: next.bundle, class_id: next.class_id, name: next.name, vendor: next.vendor } : null);
  };

  return <fieldset className="master-effect">
    <legend>{t("master_effect")} <strong className="labs-badge">LABS</strong></legend>
    {(list?.searched || effect) && <select aria-label={t("master_effect")} disabled={locked}
      value={effect ? choices.findIndex(item => sameEffect(item, effect)) : -1} onChange={event => select(Number(event.target.value))}>
      <option value={-1}>{t("master_effect_none")}</option>
      {choices.map((item, index) => <option key={`${item.bundle}/${item.class_id}`} value={index}>{label(item)}</option>)}
    </select>}
    {enabled && <div className="master-effect-actions">
      {phase === null ? <>
        {known && <button type="button" className="sek" disabled={disabled} onClick={() => open(effect)}>{t("master_effect_window")}</button>}
        <button type="button" className="sek" disabled={disabled} onClick={() => void host.search()}>{t(list?.searched ? "master_effect_search_again" : "master_effect_search")}</button>
      </> : <>
        <span className="small" role="status">{t(phase === "open" ? texts.open : `master_effect_${phase}`)}</span>
        {phase === "rendering" && <progress max={100} value={percent} aria-label={t("master_effect_rendering")} />}
        <button type="button" className="sek" onClick={host.stop}>{t(phase === "open" ? "master_effect_close" : "cancel")}</button>
      </>}
    </div>}
    {host.silent && phase === "open" && <p className="small">⚠ {t("master_effect_silent")}</p>}
    <p className="small">{t(enabled ? list?.searched ? texts.hint : "master_effect_search_hint" : "effect_disabled")}</p>
    {list?.searched && !found.length && <p className="small">{t("master_effect_empty")}</p>}
    {enabled && list && <BrokenEffects bundles={list.broken} disabled={locked} onCheck={bundle => void host.check(bundle)} />}
    {[host.error, error].map((error, index) => error != null && <ErrorState key={index} error={error} />)}
  </fieldset>;
}
