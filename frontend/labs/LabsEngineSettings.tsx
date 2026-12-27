import { useState, type ComponentType } from "react";
import { useQuery } from "@tanstack/react-query";
import { settingsQuery } from "../react/data";
import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import { labsStatusQuery, type LabsEngine, type LabsVariant } from "./api";
import "./labs.css";

/** The switch exists only where the backend offers the engine. The window opens once the switch is saved. */
export function LabsEngineSettings({ engine, variant = {}, Dialog, enabled, onChange }: {
  engine: LabsEngine; variant?: LabsVariant; Dialog: ComponentType<{ onClose: () => void }>;
  enabled: boolean; onChange: (enabled: boolean) => void;
}) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const offered = Boolean(useQuery(labsStatusQuery(engine, variant)).data);
  const saved = useQuery({ ...settingsQuery(), enabled: offered }).data?.[engine] === true;
  if (!offered) return null;
  return <div className="labs-setting">
    <Switch className="settings-toggle" name={engine} label={t(engine)}
      checked={enabled} aria-describedby={`${engine}_warning ${engine}_hint`}
      onChange={event => onChange(event.target.checked)} />
    <p id={`${engine}_warning`} className="small"><strong className="labs-badge">HIGHLY EXPERIMENTAL</strong> <strong>{t(`${engine}_warning`)}</strong></p>
    <p id={`${engine}_hint`} className="small">{t(`${engine}_hint`)}</p>
    {enabled && !saved && <p className="small" role="status">{t("labs_engine_save")}</p>}
    {enabled && saved && <button type="button" className="sek" onClick={() => setOpen(true)}>{t("labs_engine_open")}</button>}
    {open && <Dialog onClose={() => setOpen(false)} />}
  </div>;
}
