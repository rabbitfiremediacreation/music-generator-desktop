import { useQuery } from "@tanstack/react-query";
import { useId } from "react";
import { useI18n } from "../../react/i18n";
import { SongIcon } from "../../react/library/SongIcon";
import { usePlayer } from "../../react/player";
import { ErrorState } from "../../react/ui";
import type { Song } from "../../types";
import type { MasterOptions } from "../types";
import { MasterInfo } from "../MasterInfo";
import { effectsQuery } from "./api";
import { BrokenEffects } from "./BrokenEffects";
import { sameEffect, type MasterEffect } from "./types";
import type { useEffectHost } from "./useEffectHost";
import type { LiveInsert } from "./useLiveInsert";
import type { useMasterEffect } from "./useMasterEffect";
import "./effect.css";

interface Props {
  song: Song; options: MasterOptions; choice: ReturnType<typeof useMasterEffect>; host: ReturnType<typeof useEffectHost>; disabled: boolean;
  insert: LiveInsert;
}

/**
 * At most one VST 3 effect for a master. It is only there with its switch under Settings → Labs, or while the master
 * still names an effect: then it can at least be removed. Nothing is searched or loaded without a click.
 */
export function MasterEffectChoice({ song, options, choice, host, disabled, insert }: Props) {
  const { t } = useI18n(), player = usePlayer();
  const hint = useId();
  const { effect, pick } = choice, { phase } = host;
  const { enabled, available, route, loading } = insert;
  const list = useQuery({ ...effectsQuery(), enabled }).data;
  if (!enabled && !song.master?.effect && !effect) return null;

  const found = list?.effects ?? [], locked = disabled || phase !== null;
  const known = effect !== null && found.some(item => sameEffect(item, effect));
  const hasPicker = Boolean(list?.searched || effect);
  const searchLabel = t(list?.searched ? "master_effect_search_again" : "master_effect_search");
  const choices = effect && !known ? [effect, ...found] : found;
  const label = (item: MasterEffect) => item === effect && !known ? `${item.name} (${t("master_effect_not_found")})` : [item.name, item.vendor].filter(Boolean).join(" · ");
  const select = (index: number) => {
    const next = choices[index];
    const plugin = next ? { bundle: next.bundle, class_id: next.class_id, name: next.name, vendor: next.vendor } : null;
    pick(plugin);
    insert.activate(plugin);
  };
  const open = (effect: MasterEffect) => {
    if (available) return insert.windowAction();
    if (player.playing && player.song) player.play(player.song);
    void host.open(song.id, options, effect, state => pick({ ...effect, state }));
  };

  return <fieldset className="master-effect">
    <legend className="lbl"><span className="master-style-label">{t("master_effect")} <strong className="labs-badge">LABS</strong>
      {enabled && <MasterInfo id={hint} label={t("master_effect")} text={t(list?.searched ? "master_effect_hint" : "master_effect_search_hint")} />}
    </span></legend>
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
    {enabled && known && phase === null && !loading && <div className="master-effect-actions">
      <button type="button" className="sek master-effect-editor" disabled={disabled} onClick={() => open(effect)}>
        <SongIcon name="master" />{t(insert.editor ? "master_effect_close" : "master_effect_window")}
      </button>
      {available && (route
        ? <span role="status" className="master-effect-live" data-late={insert.late || undefined}>{insert.late ? t("master_insert_late") : "Live"}</span>
        : <button type="button" className="sek" onClick={() => insert.activate(effect)} disabled={disabled}>{t("master_live_insert")}</button>)}
    </div>}
    {loading && <div className="master-effect-status">
      <span className="small" role="status">{t("master_effect_loading")}</span>
      <button type="button" className="sek" onClick={() => insert.activate(null)}>{t("cancel")}</button>
    </div>}
    {enabled && phase !== null && <div className="master-effect-status">
      <span className="small" role="status">{t(`master_effect_${phase}`)}</span>
      <button type="button" className="sek" onClick={host.stop}>{t(phase === "open" ? "master_effect_close" : "cancel")}</button>
    </div>}
    {host.silent && phase === "open" && <p className="small">⚠ {t("master_effect_silent")}</p>}
    {!enabled && <p className="small">{t("effect_disabled")}</p>}
    {list?.searched && !found.length && <p className="small">{t("master_effect_empty")}</p>}
    {enabled && list && <BrokenEffects bundles={list.broken} disabled={locked} onCheck={bundle => void host.check(bundle)} />}
    {[host.error, choice.error, insert.error].map((error, index) => error != null && <ErrorState key={index} error={error} />)}
  </fieldset>;
}
