import { useQuery } from "@tanstack/react-query";
import { settingsQuery } from "../../react/data";
import { useI18n } from "../../react/i18n";
import { usePlayer } from "../../react/player";
import { ErrorState } from "../../react/ui";
import type { Song } from "../../types";
import type { MasterOptions } from "../types";
import { effectsQuery } from "./api";
import { BrokenEffects } from "./BrokenEffects";
import { sameEffect, type MasterEffect } from "./types";
import type { useEffectHost } from "./useEffectHost";
import type { useMasterEffect } from "./useMasterEffect";
import "./effect.css";

interface Props {
  song: Song; options: MasterOptions; choice: ReturnType<typeof useMasterEffect>; host: ReturnType<typeof useEffectHost>; disabled: boolean;
}

/**
 * At most one VST 3 effect for a master. It is only there with its switch under Settings → Labs, or while the master
 * still names an effect: then it can at least be removed. Nothing is searched or loaded without a click.
 */
export function MasterEffectChoice({ song, options, choice, host, disabled }: Props) {
  const { t } = useI18n(), player = usePlayer();
  const { effect, pick } = choice, { phase } = host;
  const enabled = useQuery(settingsQuery()).data?.labs_vst3 === true;
  const list = useQuery({ ...effectsQuery(), enabled }).data;
  if (!enabled && !song.master?.effect && !effect) return null;

  const found = list?.effects ?? [], locked = disabled || phase !== null;
  const known = effect !== null && found.some(item => sameEffect(item, effect));
  const choices = effect && !known ? [effect, ...found] : found;
  const label = (item: MasterEffect) => item === effect && !known ? `${item.name} (${t("master_effect_not_found")})` : [item.name, item.vendor].filter(Boolean).join(" · ");
  const select = (index: number) => {
    const next = choices[index];
    pick(next ? { bundle: next.bundle, class_id: next.class_id, name: next.name, vendor: next.vendor } : null);
  };
  const open = (effect: MasterEffect) => {
    if (player.playing && player.song) player.play(player.song);
    void host.open(song.id, options, effect, state => pick({ ...effect, state }));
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
        <span className="small" role="status">{t(`master_effect_${phase}`)}</span>
        <button type="button" className="sek" onClick={host.stop}>{t(phase === "open" ? "master_effect_close" : "cancel")}</button>
      </>}
    </div>}
    {host.silent && phase === "open" && <p className="small">⚠ {t("master_effect_silent")}</p>}
    <p className="small">{t(enabled ? list?.searched ? "master_effect_hint" : "master_effect_search_hint" : "effect_disabled")}</p>
    {list?.searched && !found.length && <p className="small">{t("master_effect_empty")}</p>}
    {enabled && list && <BrokenEffects bundles={list.broken} disabled={locked} onCheck={bundle => void host.check(bundle)} />}
    {[host.error, choice.error].map((error, index) => error != null && <ErrorState key={index} error={error} />)}
  </fieldset>;
}
