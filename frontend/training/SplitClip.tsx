import { confirm } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { trainingApi } from "./api";
import { useTrainingChange } from "./data";
import type { Clip } from "./types";

/** Cut a clip into sections of equal length. Its lyrics cannot be divided, so that needs a confirmation. */
export function SplitClip({ clip: { id, lyrics, start, end } }: { clip: Clip }) {
  const { t } = useI18n(), [seconds, setSeconds] = useState("30");
  const split = useTrainingChange(async (length: number) => {
    const sure = !lyrics || await confirm(t("training_split_sure"), { title: t("training_split_clip"), kind: "warning" });
    if (sure) await trainingApi.splitClip(id, length);
  });
  const length = Number(seconds);
  return <div className="training-split">
    <label>{t("training_section_seconds")} <input type="number" min={5} max={300} value={seconds} onChange={event => setSeconds(event.currentTarget.value)} /></label>
    <button type="button" className="sek" disabled={split.isPending || !length || end - start <= length} onClick={() => split.mutate(length)}>{t("training_split_clip")}</button>
    {split.error && <ErrorState error={split.error} />}
  </div>;
}
