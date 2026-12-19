import { useQuery } from "@tanstack/react-query";
import { useI18n } from "../react/i18n";
import type { ReuseSong, Song } from "../types";
import { flashApi } from "./api";
import { FlashExtended } from "./FlashExtend";
import { FlashSongLora } from "./FlashSongLora";
import { FlashOrigin } from "./FlashVersion";
import { FlashVersionPicker } from "./FlashVersionPicker";
import { flashText } from "./messages";
import { flashResult } from "./profile";
import { scoreProblem } from "./score-messages";
import "./flash.css";

export function FlashSongDetails({ song, onReuse, showVersions }: { song: Song; onReuse: ReuseSong; showVersions: boolean }) {
  const { language } = useI18n(), text = flashText(language);
  const result = flashResult(song), retake = song.params.flash?.retake;
  const parts = useQuery({
    queryKey: ["flash", "score-parts", song.id, song.file], queryFn: () => flashApi.scoreParts(song.id),
    enabled: showVersions && Boolean(result?.score?.trim()), retry: false, staleTime: Infinity,
  });
  if (!result || song.status !== "done") return null;
  return <>
    <FlashOrigin options={song.params.flash} />
    <FlashSongLora params={song.params} />
    {result.draft && <p className="small" role="note"><strong>{text.draft}</strong> · {text.draft_hint}</p>}
    {retake && !retake.extend && <p className="small">{text.retake_of(retake.seconds.toLocaleString(language))}</p>}
    {retake?.extend && <FlashExtended song={song} />}
    <div className="flash-song" hidden={!showVersions}>
      <FlashVersionPicker key={song.id} song={song} parts={parts.data ?? []} onReuse={onReuse} />
      {parts.error && <p className="small">{scoreProblem(parts.error, language)}</p>}
    </div>
  </>;
}
