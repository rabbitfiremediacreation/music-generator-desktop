import type { Song, SongExtension } from "../../types";
import { useI18n } from "../i18n";
import { usePlayer } from "../player";
import { InferenceSlider } from "./InferenceSlider";
import { lastCut, maxCrossfade, maxExtraSeconds } from "./song-extension";

export function SongExtensionFields({ song, duration, extension, update }: {
  song?: Song; duration: number | null; extension: SongExtension; update: (patch: Partial<SongExtension>) => void;
}) {
  const { t } = useI18n();
  const player = usePlayer();
  const { seconds, transition, cut_seconds: cut, crossfade_ms: fade } = extension;
  const previewing = player.song?.id === song?.id && player.playing && player.range?.[1] === cut;
  return <>
    <div className="inference-grid">
      <InferenceSlider label={t("extend_seconds")} name="extension_seconds" size="S" value={seconds}
        defaultValue={30} min={1} max={maxExtraSeconds(duration)} onChange={seconds => update({ seconds })} />
      {fade !== undefined && <InferenceSlider name="crossfade_ms" label={t("extend_fade")} size="S"
        min={0} max={maxCrossfade(cut)} value={fade} defaultValue={200} onChange={crossfade_ms => update({ crossfade_ms })} />}
    </div>
    <label className="field"><span className="lbl">{t("extend_transition")}</span>
      <select value={transition} onChange={event => update({ transition: event.target.value as SongExtension["transition"] })}>
        <option value="auto">{t("extend_auto")}</option>
        {duration !== null && duration >= 0.01 && <option value="manual">{t("extend_manual")}</option>}
        <option value="end">{t("extend_end")}</option>
      </select>
    </label>
    {cut !== undefined && duration !== null && <div className="extension-cut">
      <InferenceSlider label={t("extend_cut")} name="cut_seconds" min={0.01} max={lastCut(duration)}
        value={cut} defaultValue={lastCut(duration)} step={0.01} onChange={value => update({ cut_seconds: Math.round(value * 100) / 100 })} />
      {song && <button type="button" className="sek" onClick={() => player.play(song, previewing ? undefined : [Math.max(0, cut - 5), cut])}>
        <span aria-hidden="true">{previewing ? "■" : "▶"}</span> {t(previewing ? "extend_preview_stop" : "extend_preview")}
      </button>}
    </div>}
  </>;
}
