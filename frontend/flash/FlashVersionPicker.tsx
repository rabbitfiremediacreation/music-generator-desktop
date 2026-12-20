import { useId, useLayoutEffect, useRef, useState } from "react";
import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { useI18n } from "../react/i18n";
import type { ReuseFocus, ReuseSong, Song } from "../types";
import { flashApi } from "./api";
import { arrangeText } from "./arrange-messages";
import { extendText } from "./extend-messages";
import { LONGEST_SECONDS, shortestExtension } from "./extension";
import { FlashArrange } from "./FlashArrange";
import { FlashExtend } from "./FlashExtend";
import { FlashRetake } from "./FlashRetake";
import { FlashScoreVersion } from "./FlashVersion";
import { flashText } from "./messages";
import { flashResult } from "./profile";
import type { FlashScorePart } from "./types";
import { flashVersionKinds, retakeDuration } from "./versions";
import "./versions.css";

type Choice = ReuseFocus | "arrange" | "retake" | "extend";
interface Props { song: Song; parts: FlashScorePart[]; onReuse: ReuseSong }

/**
 * All ways of making a version. Switching the choice keeps pending edits in the other panels.
 * Choices that need intermediate results keep an invisible place until the backend confirms them.
 */
export function FlashVersionPicker({ song, parts, onReuse }: Props) {
  const { t, language } = useI18n(), text = flashText(language), name = useId();
  const [selection, select] = useState<Choice>();
  const fieldset = useRef<HTMLFieldSetElement>(null);
  useLayoutEffect(() => {
    if (selection) fieldset.current?.scrollIntoView?.({ block: "nearest" });
  }, [selection]);
  const duration = retakeDuration(song);
  const canExtend = duration !== null && !flashResult(song)?.draft && shortestExtension(duration) <= LONGEST_SECONDS;
  const continuation = useQuery({
    queryKey: ["models", "flash-continuation", song.id, song.file], queryFn: () => flashApi.continuation(song.id),
    staleTime: 0, placeholderData: keepPreviousData, enabled: duration !== null,
  });
  const waiting: Choice[] = duration && continuation.isPending ? canExtend ? ["retake", "extend"] : ["retake"] : [];
  const choices: Choice[] = flashVersionKinds(song);
  if (choices.length && parts.length) choices.push("arrange");
  if (duration && continuation.data?.retake) choices.push("retake");
  if (canExtend && continuation.data?.extend) choices.push("extend");
  if (!choices.length && !waiting.length)
    return duration && <p className="small" role="note">{modelErrorText(continuation.error ?? "flash_retake_unavailable", t)}</p>;
  const active = selection && choices.includes(selection) ? selection : choices[0];
  const labels = {
    style: text.version_style, lyrics: text.version_lyrics, arrange: arrangeText(language).title,
    retake: text.retake, extend: extendText(language).extend,
  };
  return <fieldset className="flash-versions" aria-label={text.new_version} ref={fieldset}>
    <div className="flash-version-choices">
      {choices.map(choice => <label key={choice}>
        <input type="radio" name={name} value={choice} checked={active === choice} onChange={() => select(choice)} />
        <span>{labels[choice]}</span>
      </label>)}
      {waiting.map(choice => <label key={choice} style={{ visibility: "hidden" }}><span>{labels[choice]}</span></label>)}
    </div>
    <div className="flash-version-body">
      {(active === "style" || active === "lyrics") && <FlashScoreVersion song={song} focus={active} onReuse={onReuse} />}
      {choices.includes("arrange") && <div className="flash-arrange" hidden={active !== "arrange"}>
        <FlashArrange song={song} parts={parts} onReuse={onReuse} />
      </div>}
      {duration && choices.includes("retake") && <div hidden={active !== "retake"}><FlashRetake song={song} duration={duration} /></div>}
      {duration && choices.includes("extend") && <div hidden={active !== "extend"}><FlashExtend song={song} duration={duration} /></div>}
    </div>
  </fieldset>;
}
