import { useI18n } from "../react/i18n";
import type { Song } from "../types";
import { MasterChoice } from "./MasterChoice";
import type { MasterOptions } from "./types";
import type { MasterEffect } from "./effect/types";
import { MasterMixer } from "./MasterMixer";
import { MasterTreatment } from "./MasterTreatment";

/** Choose between the stereo mix and separated tracks, which need an installed separation model. */
export function MasterTracks({ song, value, effect, ready, instrumental, disabled, onChange, onModels }: {
  song: Song; value: MasterOptions; effect?: MasterEffect; ready: boolean; instrumental: boolean; disabled: boolean;
  onChange: (options: MasterOptions) => void; onModels?: () => void;
}) {
  const { t } = useI18n();
  return <>
    <MasterChoice legend={t("master_basis")} value={value.tracks ? "tracks" : "stereo"} disabled={disabled} hint={t("master_basis_hint")}
      options={[{ value: "stereo", label: t("master_basis_stereo") }, { value: "tracks", label: t("master_basis_tracks"), disabled: !ready }]}
      onChange={basis => onChange({ ...value, tracks: basis === "tracks" })} />
    {!ready && <div className="master-model">
      <p className="small">{t("master_mix_model")}</p>
      {onModels && <button type="button" className="sek" onClick={onModels}>{t("master_model_manage")}</button>}
    </div>}
    {value.tracks && <MasterMixer value={value.mix} instrumental={instrumental} disabled={disabled} onChange={mix => onChange({ ...value, mix })} />}
    {value.tracks && <MasterTreatment song={song} value={value} effect={effect} instrumental={instrumental} disabled={disabled} onChange={onChange} />}
  </>;
}
