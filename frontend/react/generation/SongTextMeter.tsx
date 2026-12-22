import { useI18n } from "../i18n";
import type { SongTextBudget } from "./text-budget";
import { TextAnnouncement, TextMeter } from "./TextMeter";

/** Names the texts that share the room. */
const labelOf = (budget?: SongTextBudget) => budget?.text_from_plan ? "text_budget_plan_label" : "text_budget_label";

/** Room left for the texts of a song. */
export function SongTextMeter({ id, budget, announce }: { id: string; budget?: SongTextBudget; announce?: boolean }) {
  const { t } = useI18n();
  return <TextMeter id={id} label={t(labelOf(budget))} budget={budget?.text} announce={announce} />;
}

/** Speaks for all meters of the same budget, also for one that is folded away. */
export function SongTextAnnouncement({ budget }: { budget?: SongTextBudget }) {
  const { t } = useI18n();
  return <TextAnnouncement label={t(labelOf(budget))} budget={budget?.text} />;
}
