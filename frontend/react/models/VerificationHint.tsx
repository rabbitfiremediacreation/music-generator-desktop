import { unverifiedSection, type ModelInventorySection } from "../../installed-models";
import type { ModelCatalog } from "../../types";
import { useI18n } from "../i18n";

/** Explain why installed models are missing from the picker and lead to the list that can check them. */
export function VerificationHint({ catalog, onOpen }: { catalog: ModelCatalog; onOpen: (section: ModelInventorySection) => void }) {
  const { t } = useI18n();
  const section = unverifiedSection(catalog);
  if (!section) return null;
  return <div role="status">
    <p className="small">{t("model_verify_hint")}</p>
    <button type="button" className="sek" onClick={() => onOpen(section)}>{t("models_installed_title")}</button>
  </div>;
}
