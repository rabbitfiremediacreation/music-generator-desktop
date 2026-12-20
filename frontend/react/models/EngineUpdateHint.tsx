import { useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import { hasEngineUpdate } from "../../model-options";
import type { ModelSelection } from "../../types";
import { useI18n } from "../i18n";

/** Point to the engine settings while the chosen model runs on an outdated engine. Generation stays possible. */
export function EngineUpdateHint({ selection, onOpenEngines }: { selection: ModelSelection; onOpenEngines?: () => void }) {
  const { t } = useI18n();
  const { data: catalog, isError } = useQuery({ queryKey: ["models", "catalog"], queryFn: backend.modelCatalog, networkMode: "always", retry: false });
  if (isError || !catalog || !hasEngineUpdate(catalog, selection)) return null;
  return <div className="engine-update-hint" role="status">
    <span className="small">{t("engine_update_hint")}</span>
    {onOpenEngines && <button type="button" className="sek mini" onClick={onOpenEngines}>{t("settings_page_engines")}</button>}
  </div>;
}
