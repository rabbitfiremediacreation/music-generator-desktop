import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { GenerationProgress } from "../GenerationActivity";
import { modelErrorText } from "../expert-mode";
import { progressText } from "../progress";
import { invalidateLibrary, queryKeys } from "../react/data";
import { useI18n } from "../react/i18n";
import type { JobProgress, Rendition } from "../types";
import { flashApi } from "./api";
import { flashText } from "./messages";
import { levelSteps, qualityName } from "./quality";
import { RenderAnimation } from "./RenderAnimation";
import "./flash.css";

/** Progress of a song being rendered in another quality. The song stays playable meanwhile. */
export function FlashRendering({ rendition }: { rendition: Rendition }) {
  const { t, language } = useI18n(), client = useQueryClient();
  const text = flashText(language), name = qualityName(rendition.steps, text, rendition.sampler);
  const progress = useQuery<Record<string, JobProgress>>({ queryKey: queryKeys.progress, queryFn: async () => ({}), enabled: false }).data?.[rendition.id];
  const cancel = useMutation({ mutationFn: () => flashApi.cancelRerender(rendition.id), onSuccess: () => invalidateLibrary(client) });
  const waiting = rendition.status === "queued", label = text.rerendering(name);
  return <div className="flash-rendering" role="group" aria-label={label}>
    <RenderAnimation percent={progress?.overall_percent ?? 0} ultra={rendition.steps === levelSteps("ultra", rendition.sampler)} waiting={waiting} />
    <div className="flash-rendering-status">
      <strong>{label}</strong>
      <button type="button" className="sek mini" disabled={cancel.isPending} onClick={() => cancel.mutate()}>{t("cancel")}</button>
    </div>
    {waiting ? <p className="small" role="status">{t("waiting")}</p> : <GenerationProgress wave={false} progress={progress} label={label}
      remainingLabel={t("desktop_progress_remaining")} details={progress ? progressText(progress, t) : label} />}
    {cancel.error && <p className="setup-error" role="alert">{modelErrorText(cancel.error, t)}</p>}
  </div>;
}
