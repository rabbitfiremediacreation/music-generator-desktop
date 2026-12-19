import { useMutation, useQueryClient } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { invalidateLibrary } from "../react/data";
import { useI18n } from "../react/i18n";
import { usePlayer } from "../react/player";
import { songDuration } from "../song-result";
import type { Song } from "../types";
import { flashApi } from "./api";
import { flashText } from "./messages";
import { qualityName } from "./quality";
import { QualityLevels } from "./QualityLevels";

/** Switch between the finished renditions of a song. A playing song continues at the same position. */
export function FlashRenditions({ song }: { song: Song }) {
  const { t, language } = useI18n(), client = useQueryClient(), player = usePlayer();
  const text = flashText(language), renditions = song.renditions ?? [];
  const select = useMutation({
    mutationFn: (steps: number) => flashApi.selectQuality(song.id, steps),
    onSuccess: selected => {
      if (player.song?.id === song.id) {
        const position = player.engine.current?.getCurrentTime() ?? 0, duration = songDuration(selected);
        if (player.playing && duration) player.play(selected, [position, duration]);
        else { player.clear(song.id); player.selectSong(song.id); }
      }
      return invalidateLibrary(client);
    },
  });
  const finished = renditions.filter(item => item.status === "done").map(item => item.steps);
  const failed = renditions.filter(item => item.status === "error");
  return <>
    {finished.length > 1 && <QualityLevels name={`rendition-${song.id}`} steps={finished} sampler={song.params.flash?.sampler} value={song.params.inference_steps ?? 0}
      disabled={select.isPending} hint={text.renditions_hint} onChange={steps => select.mutate(steps)} />}
    {failed.map(item => <p key={item.id} className="setup-error">{text.rerender_failed(qualityName(item.steps, text, item.sampler))} {t(item.error ?? "")}</p>)}
    {select.error && <p className="setup-error" role="alert">{modelErrorText(select.error, t)}</p>}
  </>;
}
