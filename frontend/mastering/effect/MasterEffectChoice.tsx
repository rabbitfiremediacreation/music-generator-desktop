import { useId } from "react";
import { useI18n } from "../../react/i18n";
import { SongIcon } from "../../react/library/SongIcon";
import { usePlayer } from "../../react/player";
import type { Song } from "../../types";
import { MasterInfo } from "../MasterInfo";
import type { MasterOptions } from "../types";
import { effectApi } from "./api";
import { EffectChoice } from "./EffectChoice";
import type { MasterEffect } from "./types";
import type { useEffectHost } from "./useEffectHost";
import { useEffectList } from "./useEffectList";
import type { LiveInsert } from "./useLiveInsert";
import type { useMasterEffect } from "./useMasterEffect";

interface Props {
  song: Song; options: MasterOptions; choice: ReturnType<typeof useMasterEffect>; host: ReturnType<typeof useEffectHost>; disabled: boolean;
  insert: LiveInsert;
}

/**
 * The VST 3 effect of a master. It is only there with its switch under Settings → Labs, or while the master still names
 * an effect: then it can at least be removed.
 */
export function MasterEffectChoice({ song, options, choice, host, disabled, insert }: Props) {
  const { t } = useI18n(), player = usePlayer(), { list, has } = useEffectList();
  const hint = useId();
  const { effect, pick } = choice;
  const { enabled, available, route, loading } = insert;
  if (!enabled && !song.master?.effect && !effect) return null;

  const choose = (effect: MasterEffect | null) => { pick(effect); insert.activate(effect); };
  const open = (effect: MasterEffect) => {
    if (available) return insert.windowAction();
    if (player.playing && player.song) player.play(player.song);
    void host.open((request, onChange) => effectApi.open(song.id, options, effect, request, onChange), state => pick({ ...effect, state }));
  };
  const info = enabled && <MasterInfo id={hint} label={t("master_effect")} text={t(list?.searched ? "master_effect_hint" : "master_effect_search_hint")} />;

  return <EffectChoice effect={effect} pick={choose} host={host} disabled={disabled} errors={[choice.error, insert.error]} opened="master_effect_open" info={info}>
    {enabled && effect && has(effect) && host.phase === null && !loading && <div className="master-effect-actions">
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
  </EffectChoice>;
}
