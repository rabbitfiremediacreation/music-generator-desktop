import { useEffect, useState } from "react";
import type { CyberRotation } from "../../cybertek/settings";

const rotationMs = 60_000;

/** Move on to the next value with every new song or every minute, starting with the chosen one. `next` must be a stable function. */
export function useRotation<T extends string | number>(
  chosen: T, next: (value: T) => T, rotation: CyberRotation, songId: string | undefined,
): T {
  const [turn, setTurn] = useState({ chosen, songId, value: chosen });
  const songChanged = rotation === "song" && songId !== undefined && songId !== turn.songId;
  if (turn.chosen !== chosen) setTurn({ chosen, songId, value: chosen });
  else if (songChanged) setTurn({ chosen, songId, value: next(turn.value) });

  useEffect(() => {
    if (rotation !== "minute") return;
    const timer = setInterval(() => setTurn(last => ({ ...last, value: next(last.value) })), rotationMs);
    return () => clearInterval(timer);
  }, [rotation, chosen, next]);

  return rotation === "off" ? chosen : turn.value;
}
