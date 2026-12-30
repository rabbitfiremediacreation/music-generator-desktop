import { useQuery } from "@tanstack/react-query";
import { useId } from "react";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import type { Song } from "../types";
import { MasterInfo } from "./MasterInfo";
import { fadeSeconds, LONGEST_FADE_OUT } from "./limits";

interface Props { song: Song; value?: number; disabled: boolean; onChange: (seconds?: number) => void }

/** Fades the end of the master. A song that breaks off gets a proposal, but only the listener turns the fade on. */
export function MasterFadeOut({ song, value = 0, disabled, onChange }: Props) {
  const { t, language } = useI18n(), id = useId(), label = t("master_fade_out");
  const proposal = useQuery({
    queryKey: ["master-fade-out", song.id, song.file], queryFn: () => backend.proposeFadeOut(song.id), staleTime: Infinity, retry: false,
  }).data;
  const text = value ? fadeSeconds(value, language) : t("master_off");
  return <fieldset className="master-percent master-fade-out" disabled={disabled}>
    <legend className="lbl"><span className="master-style-label">
      <label htmlFor={id}>{label}</label>
      <MasterInfo id={`${id}-hint`} label={label} text={t("master_fade_out_hint")} />
    </span></legend>
    <div className="master-percent-row">
      <input id={id} type="range" min={0} max={LONGEST_FADE_OUT} step={0.5} value={value} aria-valuetext={text} aria-describedby={`${id}-hint`}
        onChange={event => onChange(event.currentTarget.valueAsNumber || undefined)} />
      <output htmlFor={id}>{text}</output>
    </div>
    {!value && !!proposal && <div className="master-fade-out-proposal small">
      <span>{t("master_fade_out_abrupt")}</span>
      <button type="button" className="sek" onClick={() => onChange(proposal)}>{label}: {fadeSeconds(proposal, language)}</button>
    </div>}
  </fieldset>;
}
