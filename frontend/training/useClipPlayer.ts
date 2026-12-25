import { useEffect, useRef, useState } from "react";
import type { Clip } from "./types";
import { useOnlySound } from "./useOnlySound";

/** Plays a recording or one of its clips. Only one thing sounds at a time, and nothing in a hidden area. */
export function useClipPlayer(active: boolean) {
  const silenceOthers = useOnlySound();
  const audio = useRef<HTMLAudioElement>(null), end = useRef<number | null>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => { if (!active) audio.current?.pause(); }, [active]);

  const bind = {
    ref: audio,
    onError: () => setFailed(true),
    onPlay: () => { if (audio.current) silenceOthers(audio.current); },
    onPause: () => { end.current = null; },
    onTimeUpdate: () => { if (end.current !== null && position() >= end.current) audio.current?.pause(); },
  };
  const position = () => audio.current?.currentTime ?? 0;
  function play(clip: Clip) {
    if (!audio.current) return;
    audio.current.currentTime = clip.start;
    end.current = clip.end;
    void audio.current.play().catch(() => setFailed(true));
  }
  return { bind, failed, play, position };
}
export type ClipPlayer = ReturnType<typeof useClipPlayer>;
