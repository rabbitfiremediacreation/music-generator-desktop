import { useState } from "react";
import { useI18n } from "../react/i18n";
import type { LanguageModel } from "./api";
import { LabsDialog } from "./LabsDialog";
import { weightsText } from "./weights-messages";
import { WeightsSelect } from "./WeightsSelect";

const languageModels: LanguageModel[] = ["lm", "lm-int8", "lm-int4"];

export function FlashVulkanDialog({ onClose }: { onClose: () => void }) {
  const text = weightsText(useI18n().language);
  const [language_model, setLanguageModel] = useState<LanguageModel>("lm");
  return <LabsDialog engine="labs_flash_vulkan" variant={{ language_model }} onClose={onClose}>
    <details className="labs-details">
      <summary>{text.heading}</summary>
      <WeightsSelect engine="labs_flash_vulkan" field="language_model" label={text.language_model}
        names={languageModels} value={language_model} onChange={setLanguageModel} />
      <p className="small">{text.language_model_hint}</p>
      <p className="small">{text.size_hint}</p>
    </details>
  </LabsDialog>;
}
