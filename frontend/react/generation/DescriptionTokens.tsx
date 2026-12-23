import { useI18n } from "../i18n";
import { describedBy, type SongTextBudget } from "./text-budget";
import { TextMeter } from "./TextMeter";

const METER = "text-budget-tokens", NOTE = "text-budget-tokens-note";

/** The value of `aria-describedby` for a field whose tokens this counts. */
export const describedByTokens = (budget?: SongTextBudget) =>
  describedBy(budget?.description && METER, (budget?.description || budget?.description_tokens) && NOTE);

/** Room left for description and style in tokens, or just the limit where the app cannot count them. */
export function DescriptionTokens({ budget }: { budget?: SongTextBudget }) {
  const { t, language } = useI18n(), limit = budget?.description_tokens;
  return <>
    <TextMeter id={METER} label={t("text_budget_description_label")} budget={budget?.description} announce />
    {budget?.description && <p id={NOTE} className="small">{t("text_budget_tokens_hint")} {t("text_budget_tokens_added")}</p>}
    {limit && <p id={NOTE} className="small">
      {t(limit.cut ? "text_budget_tokens_cut" : "text_budget_tokens_refused", limit.limit.toLocaleString(language))} {t("text_budget_tokens_added")} {t("text_budget_tokens_uncounted")}
    </p>}
  </>;
}
