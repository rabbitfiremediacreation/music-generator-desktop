import { useQuery } from "@tanstack/react-query";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import type { Settings, SettingsPatch } from "../types";
import { engineText } from "./engine-messages";
import "./flash.css";

/** What an installed Flash engine lets the user choose, as its catalog entry lists it. */
export function FlashEngineSettings({ settings, onChange }: { settings: Settings; onChange: (values: SettingsPatch) => void }) {
  const text = engineText(useI18n().language);
  const catalog = useQuery({ queryKey: ["models", "catalog"], queryFn: backend.modelCatalog });
  const profile = catalog.data?.profiles?.find(profile => profile.engine_settings && profile.engine_installed);
  if (!profile?.engine_settings) return null;
  const { dit_precision, low_vram, low_vram_below_ram_bytes } = profile.engine_settings;
  const lowVramRequired = catalog.data!.hardware.ram_bytes < low_vram_below_ram_bytes;
  return <details className="settings-section flash-engine-settings">
    <summary>{profile.name}</summary>
    <div className="field">
      <label className="lbl" htmlFor="flashDitPrecision">DiT precision</label>
      <select id="flashDitPrecision" value={settings.flash_dit_precision} aria-describedby="flashDitHint flashDitScope"
        onChange={event => onChange({ flash_dit_precision: event.target.value })}>
        {dit_precision.map(precision => <option key={precision}>{precision}</option>)}
      </select>
      <p id="flashDitHint" className="small">{text.dit_hint}</p>
      <p id="flashDitScope" className="small">{text.dit_scope}</p>
    </div>
    {low_vram && <div className="field">
      <Switch className="settings-toggle" name="flash_low_vram" label="Low VRAM" checked={lowVramRequired || !!settings.flash_low_vram} disabled={lowVramRequired}
        aria-describedby="flashLowVramHint" onChange={event => onChange({ flash_low_vram: event.target.checked })} />
      <p id="flashLowVramHint" className="small">{lowVramRequired ? text.low_vram_required : text.low_vram_hint}</p>
    </div>}
    <p className="small">{text.other_parts}</p>
  </details>;
}
