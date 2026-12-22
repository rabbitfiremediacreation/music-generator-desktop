import { useQuery } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { useI18n } from "../react/i18n";
import { ModelPickerDialog } from "../react/models/ModelPickerDialog";
import { flashVulkanQuery } from "./api";
import { FlashVulkanForm } from "./FlashVulkanForm";
import { FlashVulkanReport } from "./FlashVulkanReport";
import { FlashVulkanSetup } from "./FlashVulkanSetup";
import { flashVulkanText } from "./messages";
import "./labs.css";

export function FlashVulkanDialog({ onClose }: { onClose: () => void }) {
  const { t, language } = useI18n();
  const text = flashVulkanText(language);
  const { data: status, error } = useQuery(flashVulkanQuery());
  const ready = status && !status.unavailable_reason && status.models_ready;
  return <ModelPickerDialog title={text.title} onClose={onClose}>
    <div className="labs-dialog">
      <div className="labs-notice" role="note"><strong>{text.badge}</strong><p>{text.notice}</p></div>
      <p className="small">{text.origin}</p>
      {error && <p className="setup-error" role="alert">{modelErrorText(error, t)}</p>}
      {status && (ready ? <FlashVulkanForm status={status} /> : <FlashVulkanSetup status={status} />)}
      <FlashVulkanReport />
    </div>
  </ModelPickerDialog>;
}
