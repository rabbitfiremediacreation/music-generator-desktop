import { useId } from "react";
import { modelPurposes, type ModelNeed, type ModelPurpose } from "../../model-guidance";
import type { ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { NeedBadge } from "./NeedBadge";
import { OneBadge } from "./OneBadge";

export interface ModelFamilyEntry {
  id: string; name: string; purpose: ModelPurpose; icon: "wave" | "xl" | "note"; details: string;
  selection: ModelSelection; selected: boolean; recommended?: boolean; experimental?: boolean; openNative?: boolean;
}

const groups = [{ need: "one", title: "models_music" }, { need: "optional", title: "models_special" }] as const satisfies { need: ModelNeed; title: string }[];

function FamilyIcon({ icon }: Pick<ModelFamilyEntry, "icon">) {
  return <span className={`model-family-icon${icon === "xl" ? " is-xl" : ""}`} aria-hidden="true">
    {icon === "xl" ? "XL" : icon === "note" ? "♪" : <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round"><path d="M4 10v4m4-8v12m4-15v18m4-15v12m4-8v4" /></svg>}
  </span>;
}

/** List the models that create songs before the special ones nobody needs for that. */
export function ModelFamilyList({ entries, controls, disabled, onSelect }: {
  entries: ModelFamilyEntry[]; controls: string; disabled: boolean; onSelect: (selection: ModelSelection) => void;
}) {
  const { t } = useI18n();
  const listId = useId();
  return <ul className="model-family-list" aria-label={t("browser_catalog")}>
    {groups.map(({ need, title }) => {
      const members = entries.filter(entry => modelPurposes[entry.purpose].need === need);
      return members.length > 0 && <li key={need}>
        <p className="model-family-group" id={`${listId}-${need}`}>{t(title)} <NeedBadge need={need} /></p>
        <ul aria-labelledby={`${listId}-${need}`}>{members.map((entry, index) => {
          const detailsId = `${listId}-${need}-${index}`;
          return <li key={entry.id}><button type="button" className="model-family" aria-label={entry.name} aria-describedby={detailsId}
            aria-pressed={entry.selected} aria-controls={controls} disabled={disabled} onClick={() => onSelect(entry.selection)}>
            <FamilyIcon icon={entry.icon} />
            <span className="model-family-copy">
              <span className="model-family-title">{entry.name}
                {entry.recommended && <span className="model-recommended-dot" title={t("desktop_recommended")} aria-label={t("desktop_recommended")}>✦</span>}
                {entry.openNative && <OneBadge />}
                {entry.experimental && <span className="model-badge is-experimental">{t("browser_experimental")}</span>}
              </span>
              <span className="model-family-meta" id={detailsId}>{entry.details}{entry.recommended && <span className="sr-only"> · {t("desktop_recommended")}</span>}</span>
            </span>
            <span className="model-family-chevron" aria-hidden="true">›</span>
          </button></li>;
        })}</ul>
      </li>;
    })}
  </ul>;
}
