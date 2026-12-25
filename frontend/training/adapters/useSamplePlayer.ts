import { useEffect, useRef, useState } from "react";
import { useOnlySound } from "../useOnlySound";

/** Holds the players of one group. The chosen one takes over position and playback from the one before. */
export function useSamplePlayer(ids: string[], active: boolean) {
  const players = useRef(new Map<string, HTMLAudioElement>()), silenceOthers = useOnlySound();
  const [selected, setSelected] = useState<string | null>(null);
  const chosen = selected !== null && ids.includes(selected) ? selected : ids[0];
  useEffect(() => { if (!active) for (const player of players.current.values()) player.pause(); }, [active]);

  function choose(id: string) {
    const from = players.current.get(chosen), to = players.current.get(id);
    setSelected(id);
    if (!from || !to || from === to) return;
    const playing = !from.paused;
    from.pause();
    to.currentTime = from.currentTime;
    if (playing) void to.play().catch(() => {});
  }
  const bind = (id: string) => ({
    ref: (player: HTMLAudioElement | null) => { if (player) players.current.set(id, player); else players.current.delete(id); },
    onPlay: () => { const player = players.current.get(id); if (player) silenceOthers(player); },
  });
  return { chosen, choose, bind };
}
