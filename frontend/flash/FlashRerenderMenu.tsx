import { useMutation, useQueryClient } from "@tanstack/react-query";
import { PopupMenu, PopupMenuItem } from "../PopupMenu";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { EngineUpdateHint } from "../react/models/EngineUpdateHint";
import type { Song } from "../types";
import { flashApi } from "./api";
import { flashText } from "./messages";
import { flashResult } from "./profile";
import { isRendering, levelSteps, rerenderLevels } from "./quality";
import { QualityMeter } from "./QualityMeter";

/** Offer the levels a finished song does not have yet. The result joins the same song and comes from the engine of its own model. */
export function FlashRerenderMenu({ song, onError, onOpenEngines }: { song: Song; onError: (error: unknown) => void; onOpenEngines?: () => void }) {
  const client = useQueryClient(), text = flashText(useI18n().language);
  const start = useMutation({
    mutationFn: (steps: number) => flashApi.rerender(song.id, steps),
    onSuccess: () => invalidateLibrary(client), onError,
  });
  const renditions = song.renditions ?? [];
  const present = [song.params.inference_steps, ...renditions.filter(item => item.status === "done").map(item => item.steps)];
  const { model_selection: selection, flash } = song.params, sampler = flash?.sampler;
  const stepsOf = (level: typeof rerenderLevels[number]) => levelSteps(level, sampler);
  const missing = rerenderLevels.filter(level => !present.includes(stepsOf(level)));
  const result = flashResult(song);
  if (song.status !== "done" || song.audio_missing || !result || result.draft || flash?.retake || !missing.length) return null;
  return <PopupMenu label={text.rerender} className="sek icon download fmt download-format-trigger flash-rerender-trigger" menuClassName="flash-rerender-menu"
    disabled={start.isPending || renditions.some(isRendering)} triggerContent="HQ">
    {close => <>
      <div aria-hidden="true" className="small">{text.rerender}</div>
      {missing.map(level => <PopupMenuItem key={level} close={close} data-level={level} onChoose={() => start.mutate(stepsOf(level))}>
        <QualityMeter steps={stepsOf(level)} sampler={sampler} />{text.quality_levels[level]}
        <span className="small">{text.rerender_steps(stepsOf(level))}</span>
      </PopupMenuItem>)}
      {selection && <EngineUpdateHint selection={selection} onOpenEngines={onOpenEngines} closeMenu={close} />}
    </>}
  </PopupMenu>;
}
