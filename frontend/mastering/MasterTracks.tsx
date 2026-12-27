import { useI18n } from "../react/i18n";
import { MasterChoice } from "./MasterChoice";
import type { MasterOptions } from "./types";

/** Choose between the stereo mix and separated tracks, which need an installed separation model unless the song already has them. */
export function MasterTracks({ value, ready, disabled, onChange, onModels }: {
  value: MasterOptions; ready: boolean; disabled: boolean;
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
  </>;
}
