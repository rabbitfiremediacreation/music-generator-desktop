import { LabsDialog } from "./LabsDialog";

export function FlashVulkanDialog({ onClose }: { onClose: () => void }) {
  return <LabsDialog engine="labs_flash_vulkan" onClose={onClose} />;
}
