import { useMutation, useQueryClient } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { progressText } from "../progress";
import { invalidateLibrary } from "../react/data";
import { useJobProgress } from "../react/generation/GenerationStatus";
import { useI18n } from "../react/i18n";
import { audioTime } from "../song-result";
import type { JobProgress, Rendition } from "../types";
import { flashApi } from "./api";
import { flashText } from "./messages";
import { levelSteps, qualityName } from "./quality";
import { RenderAnimation } from "./RenderAnimation";
import "./flash.css";

/** Progress of a song being rendered in another quality. The song stays playable meanwhile. */
export function FlashRendering({ rendition, queueProgress }: { rendition: Rendition; queueProgress?: JobProgress | null }) {
  const { t, language } = useI18n(), client = useQueryClient();
  const text = flashText(language), name = qualityName(rendition.steps, text, rendition.sampler);
  const progress = useJobProgress(rendition.id, queueProgress);
  const cancel = useMutation({ mutationFn: () => flashApi.cancelRerender(rendition.id), onSuccess: () => invalidateLibrary(client) });
  const waiting = rendition.status === "queued", label = waiting ? `${name} · ${t("waiting")}` : text.rerendering(name);
  const percent = progress?.overall_percent, remaining = progress?.estimated_remaining_seconds;
  const details = progress && progressText(progress, t);
  const estimate = remaining && remaining > 0 ? `${t("desktop_progress_remaining")} ≈ ${audioTime(remaining)}` : details;
  return <div className="flash-rendering">
    <div role="progressbar" aria-label={label} aria-valuenow={percent} title={details}>
      <RenderAnimation percent={percent ?? 0} ultra={rendition.steps === levelSteps("ultra", rendition.sampler)} waiting={waiting} />
    </div>
    <div className="flash-rendering-status">
      <strong>{label}</strong>
      {percent !== undefined && <span>{percent > 0 && percent < 100 && "≈ "}{percent}%</span>}
      {estimate && <span className="small">{estimate}</span>}
      <button type="button" className="sek mini" disabled={cancel.isPending} onClick={() => cancel.mutate()}>{t("cancel")}</button>
    </div>
    {cancel.error && <p className="setup-error" role="alert">{modelErrorText(cancel.error, t)}</p>}
  </div>;
}
