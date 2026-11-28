import { useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { drumApi, drumPads, padIndex, type DrumKit, type DrumPad, type PadSettings } from "../../../drums";
import { stemError } from "../../../stems";
import { useI18n } from "../../i18n";
import { sampleName, updatePad } from "./kit";

type NumericSetting = "tune" | "decay" | "gain_db" | "pan" | "velocity";

/** Slider range, step and display scale (stored value × scale) per numeric pad setting. */
const fields: readonly [NumericSetting, string, number, number, number, number][] = [
  ["tune", "drum_tune", -24, 24, .5, 1],
  ["decay", "drum_decay", 5, 100, 1, 100],
  ["gain_db", "drum_gain", -48, 12, .5, 1],
  ["pan", "drum_pan", -100, 100, 1, 100],
  ["velocity", "drum_velocity", 0, 100, 1, 100],
];

function PadTuning({ settings, disabled, onChange }: {
  settings: PadSettings; disabled: boolean; onChange: (patch: Partial<PadSettings>) => void;
}) {
  const { t } = useI18n();
  return <details className="drum-pad-tuning">
    <summary>{t("drum_pad_settings")}</summary>
    <div className="drum-pad-fields">
      {fields.map(([key, label, min, max, step, scale]) => <label key={key} className="field">
        <span>{t(label)} <output>{Math.round(settings[key] * scale * 10) / 10}</output></span>
        <input type="range" min={min} max={max} step={step} value={settings[key] * scale} disabled={disabled}
          onChange={event => onChange({ [key]: Number(event.target.value) / scale })} />
      </label>)}
      <label className="drum-pad-choke"><input type="checkbox" checked={settings.choke} disabled={disabled}
        onChange={event => onChange({ choke: event.target.checked })} />{t("drum_choke")}</label>
    </div>
  </details>;
}

/** Kit choice, saving, and per-pad sample and tuning controls. */
export function DrumPads({ kit, kits, disabled, onChange }: {
  kit: DrumKit; kits: DrumKit[]; disabled: boolean; onChange: (kit: DrumKit) => void;
}) {
  const { t } = useI18n();
  const client = useQueryClient();
  const [status, setStatus] = useState("");
  const [busy, setBusy] = useState(false);
  const locked = disabled || busy;

  async function run(task: () => Promise<string>) {
    setBusy(true);
    setStatus("");
    try { setStatus(await task()); } catch (cause) { setStatus(stemError(cause, t)); } finally { setBusy(false); }
  }

  const save = () => run(async () => {
    const saved = await drumApi.saveKit(kit);
    onChange(saved);
    await client.invalidateQueries({ queryKey: ["stem-drum-kits"] });
    return t("drum_kit_saved");
  });

  const loadSample = (pad: DrumPad) => run(async () => {
    const digest = await drumApi.pickSample(`${t("drum_load_sample")} · ${t(`drum_pad_${pad}`)}`);
    if (digest) onChange(updatePad(kit, pad, { sample: { custom: digest } }));
    return "";
  });

  return <section className="drum-kit" aria-label={t("drum_kit")}>
    <div className="drum-kit-controls">
      <label className="field">{t("drum_kit")}
        <select value={kits.some(item => item.id === kit.id) ? kit.id : ""} disabled={locked}
          onChange={event => { const next = kits.find(item => item.id === event.target.value); if (next) onChange(next); }}>
          {!kits.some(item => item.id === kit.id) && <option value="">{kit.name}</option>}
          {kits.map(item => <option key={item.id} value={item.id}>{item.name}</option>)}
        </select>
      </label>
      <label className="field">{t("drum_kit_name")}
        <input maxLength={80} value={kit.name} disabled={locked} onChange={event => onChange({ ...kit, name: event.target.value })} />
      </label>
      <button type="button" className="sek" disabled={locked || !kit.name.trim()} onClick={() => void save()}>{t("drum_save_kit")}</button>
      {status && <span className="small" role="status">{status}</span>}
    </div>
    <div className="drum-pads">
      {drumPads.map(pad => {
        const settings = kit.pads[padIndex(pad)];
        return <div key={pad} className="drum-pad" data-pad={pad}>
          <div className="drum-pad-head">
            <strong>{t(`drum_pad_${pad}`)}</strong>
            <span className="small" title={sampleName(settings.sample)}>{sampleName(settings.sample)}</span>
            <button type="button" className="sek mini" disabled={locked} onClick={() => void loadSample(pad)}>{t("drum_load_sample")}</button>
          </div>
          <PadTuning settings={settings} disabled={locked} onChange={patch => onChange(updatePad(kit, pad, patch))} />
        </div>;
      })}
    </div>
  </section>;
}
