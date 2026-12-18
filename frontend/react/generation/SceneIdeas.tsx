import { useEffect, useRef, useState } from "react";
import { backend } from "../../backend";
import { modelErrorText } from "../../expert-mode";
import type { MusicSuggestion } from "../../types";
import { useI18n } from "../i18n";

/** Only keep the current scene in memory. Closing or changing it cancels that exact request. */
export function SceneIdeas({ frames, duration, onApply, disabled }: {
  frames: string[]; duration: number; onApply: (idea: MusicSuggestion) => void; disabled: boolean;
}) {
  const { t } = useI18n();
  const active = useRef<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [ideas, setIdeas] = useState<MusicSuggestion[]>([]);
  const [error, setError] = useState<unknown>(null);

  useEffect(() => () => {
    const id = active.current;
    active.current = null;
    if (id) void backend.cancelImageAnalysis(id).catch(() => {});
  }, []);

  function cancel() {
    const id = active.current;
    if (!id) return;
    active.current = null;
    void backend.cancelImageAnalysis(id).catch(setError).finally(() => setBusy(false));
  }

  async function suggest() {
    if (active.current) return;
    const id = crypto.getRandomValues(new Uint32Array(4)).join("-");
    active.current = id;
    setBusy(true);
    setError(null);
    try {
      const { suggestions } = await backend.suggestMusicFromImages(frames, duration, id);
      if (active.current === id) setIdeas(suggestions);
    } catch (reason) {
      if (active.current === id && (reason as Error).message !== "Operation cancelled") setError(reason);
    } finally {
      if (active.current === id) { active.current = null; setBusy(false); }
    }
  }

  return <>
    {busy ? <div className="scene-running">
      <span className="small" role="status">{t("vision_analyzing")}</span>
      <button type="button" className="sek" onClick={cancel}>{t("cancel")}</button>
    </div> : !ideas.length &&
      <button type="button" className="sek" disabled={disabled} onClick={() => void suggest()}>{t("vision_suggest")}</button>}
    {error != null && <p className="setup-error" role="alert">{modelErrorText(error, t)}</p>}
    {ideas.map((idea, i) => <div key={i} className="scene-idea">
      <strong>{idea.style}</strong>
      <span className="small">{idea.bpm} BPM · {idea.timesignature}/{idea.timesignature === "6" ? 8 : 4}</span>
      <p>{idea.prompt}</p>
      <button type="button" className="sek" disabled={disabled} onClick={() => onApply(idea)}>{t(i === 0 ? "vision_apply_a" : "vision_apply_b")}</button>
    </div>)}
  </>;
}
