import { useI18n } from "../i18n";
import { exceeds, type TextBudget } from "./text-budget";
import "./text-budget.css";

type Level = "free" | "near" | "over";
const NEARLY_FULL = 0.9;

function levelOf(budget: TextBudget): Level {
  if (exceeds(budget)) return "over";
  return budget.used >= budget.limit * NEARLY_FULL ? "near" : "free";
}

/** Bytes mean nothing to users, so they appear as a share. It reads 100 % only at the limit itself. */
function useAmount() {
  const { t, language } = useI18n();
  const number = (value: number) => value.toLocaleString(language);
  return ({ used, limit, unit }: TextBudget) => {
    const over = used > limit;
    if (unit !== "bytes") {
      const prefix = unit === "tokens" ? "text_budget_tokens" : "text_budget";
      return over ? t(`${prefix}_excess`, number(used - limit), number(limit)) : t(`${prefix}_free`, number(limit - used), number(limit));
    }
    const percent = used / limit * 100;
    return t("text_budget_share", number(over ? Math.ceil(percent) : Math.floor(percent)));
  };
}

function useWarning(budget?: TextBudget | null) {
  const { t } = useI18n(), level = budget ? levelOf(budget) : "free";
  return { level, warning: level === "free" ? undefined : t(`text_budget_${level}`) };
}

/** Tells screen readers about the change to nearly full or too long, not about every key press. */
export function TextAnnouncement({ label, budget }: { label?: string; budget?: TextBudget | null }) {
  const { warning } = useWarning(budget);
  return <span className="sr-only" role="status">{warning && [label, warning].filter(Boolean).join(": ")}</span>;
}

/** Room left for a text. */
export function TextMeter({ id, label, budget, announce }: { id?: string; label?: string; budget?: TextBudget | null; announce?: boolean }) {
  const { t } = useI18n(), amount = useAmount();
  const { level, warning } = useWarning(budget);
  return <>
    {budget && <div id={id} className="text-meter small" data-level={level}>
      {label && <span>{label}</span>}
      <span className="text-meter-amount">{warning && <strong>{warning}: </strong>}{amount(budget)}</span>
      <span className="text-meter-bar" aria-hidden="true"><span style={{ inlineSize: `${Math.min(100, budget.used / budget.limit * 100)}%` }} /></span>
      {budget.unit === "bytes" && <span className="text-meter-note">{t("text_budget_share_hint")}</span>}
    </div>}
    {announce && <TextAnnouncement label={label} budget={budget} />}
  </>;
}
