import { useMutation } from "@tanstack/react-query";
import { useId, useState } from "react";
import { backend } from "../../backend";
import { useI18n } from "../../react/i18n";
import { ErrorState } from "../../react/ui";
import type { Song } from "../../types";
import { MAX_DYNAMIC_BANDS } from "../limits";
import { MasterChoice } from "../MasterChoice";
import { MasterInfo } from "../MasterInfo";
import { isInstrumental } from "../song";
import { MASTER_TRACKS, type MasterDynamicBand, type MasterDynamicEq as DynamicEq } from "../types";
import { MasterDynamicBandControls } from "./MasterDynamicBandControls";
import "./dynamic-eq.css";

/** Where a voice often turns harsh. The threshold lies where usual peaks of this range end. */
const NEW_BAND: MasterDynamicBand = { frequency: 3000, q: 1, threshold: -6, reduction: 3 };
/** The channels a proposal may fill. It replaces all of them, so that song and track never lower the same twice. */
const PROPOSED = ["song", "vocals", "other"] as const;

interface Props { song: Song; value?: DynamicEq; tracks: boolean; disabled: boolean; onChange: (value: DynamicEq) => void }

/**
 * Dynamic EQ for the whole song and, with separated tracks, for each of them. It is off without bands. A proposal only
 * fills in bands that the listener then sees, hears live and may change.
 */
export function MasterDynamicEq({ song, value = {}, tracks, disabled, onChange }: Props) {
  const { t } = useI18n(), id = useId();
  const channels = ["song", ...tracks ? MASTER_TRACKS.filter(track => track !== "vocals" || !isInstrumental(song)) : []] as const;
  const [chosen, setChannel] = useState<keyof DynamicEq>("song");
  const channel = channels.find(name => name === chosen) ?? "song";
  const bands = value[channel] ?? [];
  const name = (channel: keyof DynamicEq) => t(channel === "song" ? "master_dynamic_eq_song" : `stem_role_${channel}`);
  const label = (channel: keyof DynamicEq) => `${name(channel)}${value[channel]?.length ? ` (${value[channel].length})` : ""}`;
  const change = (bands: MasterDynamicBand[]) => onChange({ ...value, [channel]: bands });
  const proposal = useMutation({
    mutationFn: () => backend.proposeMasterDynamicEq(song.id, tracks),
    onSuccess: proposed => {
      const found = PROPOSED.filter(channel => proposed[channel]?.length);
      if (!found.length) return;
      onChange({ ...value, ...Object.fromEntries(PROPOSED.map(channel => [channel, proposed[channel] ?? []])) });
      setChannel(found[0]);
    },
  });
  const nothing = proposal.data && !PROPOSED.some(channel => proposal.data[channel]?.length);
  return <fieldset className="master-dynamic-eq" disabled={disabled || proposal.isPending}>
    <legend className="lbl"><span className="master-style-label">{t("master_dynamic_eq")}
      <MasterInfo id={`${id}-hint`} label={t("master_dynamic_eq")} text={t("master_dynamic_eq_hint")} />
    </span></legend>
    <div className="master-dynamic-eq-head">
      {channels.length > 1 && <MasterChoice layout="compact" legend={t("master_dynamic_eq_channel")} value={channel}
        options={channels.map(channel => ({ value: channel, label: label(channel) }))} onChange={setChannel} />}
      <button type="button" className="sek" onClick={() => proposal.mutate()}>{t(proposal.isPending ? "master_dynamic_eq_measuring" : "master_dynamic_eq_propose")}</button>
      <button type="button" className="sek" disabled={bands.length >= MAX_DYNAMIC_BANDS} onClick={() => change([...bands, NEW_BAND])}>{t("master_dynamic_eq_add")}</button>
    </div>
    {nothing && <p className="small" role="status">{t("master_dynamic_eq_none")}</p>}
    {proposal.error && <ErrorState error={proposal.error} />}
    {bands.length > 0 ? <div className="master-dynamic-bands">
      {bands.map((band, index) => <MasterDynamicBandControls key={index} label={`${name(channel)} · ${t("master_dynamic_eq_band")} ${index + 1}`} band={band}
        onChange={next => change(bands.map((old, at) => at === index ? next : old))} onRemove={() => change(bands.filter((_, at) => at !== index))} />)}
    </div> : <p className="small">{t("master_dynamic_eq_off")}</p>}
  </fieldset>;
}
