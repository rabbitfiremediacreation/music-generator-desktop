import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { settingsQuery } from "../react/data";
import { useI18n } from "../react/i18n";
import { Switch } from "../Switch";
import { flashVulkanQuery } from "./api";
import { FlashVulkanDialog } from "./FlashVulkanDialog";
import "./labs.css";

/** The switch exists only where the backend offers the engine. The window opens once the switch is saved. */
export function FlashVulkanSettings({ enabled, onChange }: { enabled: boolean; onChange: (enabled: boolean) => void }) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const offered = Boolean(useQuery(flashVulkanQuery()).data);
  const saved = useQuery({ ...settingsQuery(), enabled: offered }).data?.labs_flash_vulkan === true;
  if (!offered) return null;
  return <>
    <Switch className="settings-toggle" name="labs_flash_vulkan" label={t("labs_flash_vulkan")}
      checked={enabled} aria-describedby="labsFlashVulkanWarning labsFlashVulkanHint"
      onChange={event => onChange(event.target.checked)} />
    <p id="labsFlashVulkanWarning" className="small"><strong className="labs-badge">HIGHLY EXPERIMENTAL</strong> <strong>{t("labs_flash_vulkan_warning")}</strong></p>
    <p id="labsFlashVulkanHint" className="small">{t("labs_flash_vulkan_hint")}</p>
    {enabled && !saved && <p className="small" role="status">{t("labs_flash_vulkan_save")}</p>}
    {enabled && saved && <button type="button" className="sek" onClick={() => setOpen(true)}>{t("labs_flash_vulkan_open")}</button>}
    {open && <FlashVulkanDialog onClose={() => setOpen(false)} />}
  </>;
}
