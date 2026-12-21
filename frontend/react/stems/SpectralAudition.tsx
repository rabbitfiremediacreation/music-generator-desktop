import { useEffect, useRef, useState } from "react";
import { stemApi, stemError, type RepairSelection } from "../../stems";
import { useI18n } from "../i18n";
import { decodePairs, startLoop, type Buffers, type Loop, type Mode } from "../audio/ab-loop";

interface Player {
  context: AudioContext;
  buffers?: Buffers;
  loop?: Loop;
}

export function SpectralAudition({ id, role, rate, selection }: {
  id: string; role: string; rate: number; selection?: RepairSelection;
}) {
  const { t } = useI18n();
  const player = useRef<Player>(null);
  const side = useRef<Mode>("before");
  const [mode, setMode] = useState<Mode>("before");
  const [phase, setPhase] = useState<"idle" | "loading" | "playing">("idle");
  const [error, setError] = useState("");
  useEffect(() => () => {
    const active = player.current;
    player.current = null;
    if (active) void active.context.close().catch(() => {});
  }, []);

  function select(next: Mode) {
    side.current = next;
    setMode(next);
    player.current?.loop?.select(next);
  }

  async function play() {
    if (!selection || phase !== "idle") return;
    setPhase("loading");
    setError("");
    let active = player.current;
    try {
      if (!active) {
        if (typeof AudioContext === "undefined") throw new Error("stem_audio_unavailable");
        active = { context: new AudioContext() };
        player.current = active;
      }
      const [, bytes] = await Promise.all([
        active.context.resume(), active.buffers ? undefined : stemApi.spectralAudition(id, role, selection),
      ]);
      if (player.current !== active) return;
      const buffers = bytes ? decodePairs(active.context, bytes, rate) : active.buffers;
      if (!buffers) throw new Error("stem_spectral_failed");
      active.buffers = buffers;
      active.loop = startLoop(active.context, active.buffers, side.current);
      setPhase("playing");
    } catch (cause) {
      if (player.current !== active) return;
      setError(stemError(cause, t));
      setPhase("idle");
    }
  }

  function stop() {
    const active = player.current;
    if (active) {
      active.loop?.stop();
      active.loop = undefined;
    }
    setPhase("idle");
  }

  return <div className="spectral-audition">
    <button type="button" className="sek" disabled={!selection || phase === "loading"}
      onClick={phase === "playing" ? stop : () => void play()}>
      {t(phase === "playing" ? "stem_spectral_audition_stop" : phase === "loading" ? "stem_spectral_audition_loading" : "stem_spectral_audition")}
    </button>
    <div className="mixer-monitor" role="group" aria-label={t("stem_spectral_compare")}>
      {(["before", "after"] as const).map(option => <button type="button" key={option} disabled={!selection}
        aria-pressed={mode === option} onClick={() => select(option)}>{t(`stem_spectral_${option}`)}</button>)}
    </div>
    {error && <p className="err" role="alert">{error}</p>}
  </div>;
}
