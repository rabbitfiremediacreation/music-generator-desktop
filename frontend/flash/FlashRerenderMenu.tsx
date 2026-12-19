import { useMutation, useQueryClient } from "@tanstack/react-query";
import { PopupMenu, PopupMenuItem } from "../PopupMenu";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import type { Song } from "../types";
import { flashApi } from "./api";
import { flashText } from "./messages";
import { flashResult } from "./profile";
import { isRendering, levelSteps, rerenderLevels } from "./quality";

/** Offer the levels a finished song does not have yet. The result joins the same song. */
export function FlashRerenderMenu({ song, onError }: { song: Song; onError: (error: unknown) => void }) {
  const client = useQueryClient(), text = flashText(useI18n().language);
  const start = useMutation({
    mutationFn: (steps: number) => flashApi.rerender(song.id, steps),
    onSuccess: () => invalidateLibrary(client), onError,
  });
  const renditions = song.renditions ?? [];
  const present = [song.params.inference_steps, ...renditions.filter(item => item.status === "done").map(item => item.steps)];
  const stepsOf = (level: typeof rerenderLevels[number]) => levelSteps(level, song.params.flash?.sampler);
  const missing = rerenderLevels.filter(level => !present.includes(stepsOf(level)));
  const result = flashResult(song);
  if (song.status !== "done" || song.audio_missing || !result || result.draft || song.params.flash?.retake || !missing.length) return null;
  return <PopupMenu label={text.rerender} className="sek icon download fmt download-format-trigger flash-rerender-trigger"
    disabled={start.isPending || renditions.some(isRendering)} triggerContent="HQ">
    {close => missing.map(level => <PopupMenuItem key={level} close={close} data-level={level} onChoose={() => start.mutate(stepsOf(level))}>
      {text.quality_levels[level]}<span className="download-format-metadata">{text.rerender_steps(stepsOf(level))}</span>
    </PopupMenuItem>)}
  </PopupMenu>;
}
