import { useEffect, useEffectEvent, useState } from "react";
import { effectApi } from "../../mastering/effect/api";
import { EffectChoice } from "../../mastering/effect/EffectChoice";
import { sameEffect, type MasterEffect, type TrackEffect } from "../../mastering/effect/types";
import { useEffectHost } from "../../mastering/effect/useEffectHost";
import { useEffectList } from "../../mastering/effect/useEffectList";
import { useI18n } from "../i18n";
import { SongIcon } from "../library/SongIcon";
import { Dialog } from "../ui";
import { effectSettings } from "./track-effects";

/**
 * Choose the VST 3 effect of one track. Once its window is closed the whole track goes through it, unless `applied` is
 * exactly that already. With another `source` than before, the applied effect is rendered again right away. Nothing
 * changes in the mix until `onFinish` or `onRemove`.
 */
export function TrackEffectDialog({ project, name, source, applied, onFinish, onRemove, onClose }: {
  project: string; name: string; source: string; applied?: TrackEffect;
  onFinish: (result: TrackEffect) => void; onRemove: () => void; onClose: () => void;
}) {
  const { t } = useI18n(), host = useEffectHost(), { enabled, list, has } = useEffectList();
  const [effect, pick] = useState<MasterEffect | null>(() => applied ? effectSettings(applied) : null);
  const idle = host.phase === null, title = `${t("master_effect")} · ${name}`;
  const usable = effect && has(effect) ? effect : null;
  const finished = (effect: MasterEffect) =>
    applied?.source === source && sameEffect(applied, effect) && applied.state === effect.state;

  const render = (effect: MasterEffect) => host.render(async (request, onProgress) => {
    onFinish(await effectApi.applyToTrack(project, source, effect, request, onProgress));
  });
  async function open(effect: MasterEffect) {
    let last = effect;
    const closed = await host.open((request, onChange) => effectApi.openForTrack(project, source, effect, request, onChange),
      state => { last = { ...effect, state }; pick(last); });
    if (closed && !finished(last)) await render(last);
  }
  const repeat = useEffectEvent(() => { if (applied && applied.source !== source) void render(effectSettings(applied)); });
  useEffect(() => {
    const timer = setTimeout(repeat);
    return () => clearTimeout(timer);
  }, []);

  return <Dialog open title={title} onClose={onClose} busy={!idle} className="track-effect-dialog">
    <div className="col-title">{title}</div>
    <EffectChoice effect={effect} pick={pick} host={host} disabled={false} errors={[]} opened="stem_effect_open">
      {usable && idle && <div className="master-effect-actions">
        <button type="button" className="sek master-effect-editor" onClick={() => void open(usable)}><SongIcon name="master" />{t("master_effect_window")}</button>
      </div>}
      {enabled && <p className="small">{t(list?.searched ? "stem_effect_hint" : "master_effect_search_hint")}</p>}
    </EffectChoice>
    <div className="stem-row">
      {usable && !finished(usable) && <button type="button" className="aktion" disabled={!idle}
        onClick={() => void render(usable)}>{t("stem_effect_render")}</button>}
      {!effect && applied && <button type="button" className="aktion" disabled={!idle} onClick={onRemove}>{t("stem_effect_remove")}</button>}
      <button type="button" className="sek" disabled={!idle} onClick={onClose}>{t("desktop_close")}</button>
    </div>
  </Dialog>;
}
