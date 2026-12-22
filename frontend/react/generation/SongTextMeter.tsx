import { useI18n } from "../i18n";
import type { SongTextBudget } from "./text-budget";
import { TextMeter } from "./TextMeter";

/** Room left for the texts of a song, naming those that share it. */
export function SongTextMeter({ id, budget, announce }: { id: string; budget?: SongTextBudget; announce?: boolean }) {
  const { t } = useI18n();
  return <TextMeter id={id} label={t(budget?.text_from_plan ? "text_budget_plan_label" : "text_budget_label")} budget={budget?.text} announce={announce} />;
}
