import type { TrainedLora } from "../../types";
import { useI18n } from "../i18n";

/** What helps with an adapter of the user's own training. The trigger word is only a hint. */
export function TrainedLoraNote({ trained }: { trained: TrainedLora }) {
  const { t } = useI18n();
  return <p className="small">{t("training_strength_hint")}{trained.trigger && ` ${t("training_trigger_note", trained.trigger)}`}</p>;
}
