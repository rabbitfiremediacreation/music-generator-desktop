import { useI18n } from "../i18n";
import type { TokenLimit } from "./text-budget";

/** Names a limit of the model itself that the app cannot count yet. */
export function TokenNote({ id, tokens }: { id: string; tokens?: TokenLimit | null }) {
  const { t, language } = useI18n();
  if (!tokens) return null;
  return <p id={id} className="small">{t(tokens.cut ? "text_budget_tokens_cut" : "text_budget_tokens_refused", tokens.limit.toLocaleString(language))} {t("text_budget_tokens_note")}</p>;
}
