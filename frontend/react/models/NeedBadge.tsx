import type { ModelNeed } from "../../model-guidance";
import { useI18n } from "../i18n";
import "./model-browser.css";

/** Mark whether songs need a model of this kind or work without it. */
export function NeedBadge({ need }: { need: ModelNeed }) {
  const { t } = useI18n();
  return <span className={`model-badge${need === "one" ? " is-needed" : ""}`}>{t(`need_${need}`)}</span>;
}
