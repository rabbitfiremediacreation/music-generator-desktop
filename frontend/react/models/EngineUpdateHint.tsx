import { useId } from "react";
import { useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import { hasEngineUpdate } from "../../model-options";
import { PopupMenuItem } from "../../PopupMenu";
import type { ModelSelection } from "../../types";
import { useI18n } from "../i18n";

/**
 * Point to the engine settings while the given model runs on an outdated engine. Generation stays possible.
 * Inside a popup menu, `closeMenu` makes the way there a menu item, which the arrow keys reach.
 */
export function EngineUpdateHint({ selection, onOpenEngines, closeMenu }: { selection: ModelSelection; onOpenEngines?: () => void; closeMenu?: () => void }) {
  const { t } = useI18n(), hintId = useId();
  const { data: catalog, isError } = useQuery({ queryKey: ["models", "catalog"], queryFn: backend.modelCatalog, networkMode: "always", retry: false });
  if (isError || !catalog || !hasEngineUpdate(catalog, selection)) return null;
  const label = t("settings_page_engines");
  return <div className="engine-update-hint" role={closeMenu ? "group" : "status"}>
    <span id={hintId} className="small">{t("engine_update_hint")}</span>
    {onOpenEngines && (closeMenu
      ? <PopupMenuItem close={closeMenu} onChoose={onOpenEngines} aria-describedby={hintId}>{label}</PopupMenuItem>
      : <button type="button" className="sek mini" onClick={onOpenEngines}>{label}</button>)}
  </div>;
}
