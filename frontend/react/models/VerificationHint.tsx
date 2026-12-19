import { unverifiedSection } from "../../creator-models";
import type { ModelInventorySection } from "../../installed-models";
import type { ModelCatalog, ModelSelection } from "../../types";
import { useI18n } from "../i18n";

/** Explain why installed models are missing from the picker and lead to the list that can check them. */
export function VerificationHint({ catalog, chosen, onOpen }: {
  catalog: ModelCatalog; chosen: ModelSelection | undefined; onOpen: (section: ModelInventorySection) => void;
}) {
  const { t } = useI18n();
  const section = unverifiedSection(catalog, chosen);
  if (!section) return null;
  return <div role="status">
    <p className="small">{t("model_verify_hint")}</p>
    <button type="button" className="sek" onClick={() => onOpen(section)}>{t("models_installed_title")}</button>
  </div>;
}
