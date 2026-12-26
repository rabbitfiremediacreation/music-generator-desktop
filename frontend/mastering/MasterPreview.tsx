import { useEffect, useEffectEvent, useRef, useState } from "react";
import { backend } from "../backend";
import { decodePairs, startLoop, type Loop, type Mode } from "../react/audio/ab-loop";
import { useI18n } from "../react/i18n";
import { playerVolume, usePlayer } from "../react/player";
import { ErrorState } from "../react/ui";
import { MasterChoice } from "./MasterChoice";
import type { MasterEffect } from "./effect/types";
import type { MasterOptions } from "./types";

/**
 * Every preview gets its own, ever growing number, so stopping one never cancels a newer one. The backend refuses
 * numbers below the newest it saw, so they start at the clock and keep growing across reloads of the window.
 */
let requests = Date.now();

/**
 * Hear the loudest passage with the current settings, switchable against the original at the same loudness.
 * It pauses the player, at the listener's volume, and gives way when the player starts, the settings change
 * or a master begins.
 */
export function MasterPreview({ song, options, effect, disabled }: { song: string; options: MasterOptions; effect?: MasterEffect; disabled: boolean }) {
  const { t } = useI18n(), player = usePlayer();
  const context = useRef<AudioContext>(null), loop = useRef<Loop>(null), pending = useRef(0), side = useRef<Mode>("after");
  const [mode, setMode] = useState<Mode>("after");
  const [phase, setPhase] = useState<"idle" | "loading" | "playing">("idle");
  const [error, setError] = useState<unknown>(null);
  const wanted = JSON.stringify([options, effect]);
  const halt = useEffectEvent(stop);
  useEffect(() => () => halt(), [wanted]);
  useEffect(() => { if (disabled) halt(); }, [disabled]);
  useEffect(() => { if (player.playing) halt(); }, [player.playing]);
  useEffect(() => () => void context.current?.close().catch(() => {}), []);

  function stop() {
    if (pending.current) void backend.cancelMasterPreview(pending.current).catch(() => {});
    pending.current = 0;
    loop.current?.stop();
    loop.current = null;
    setPhase("idle");
  }

  async function play() {
    const request = ++requests;
    pending.current = request;
    setPhase("loading");
    setError(null);
    if (player.playing && player.song) player.play(player.song);
    try {
      context.current ??= new AudioContext();
      const [, bytes] = await Promise.all([context.current.resume(), backend.previewMaster(song, options, request, effect)]);
      if (pending.current !== request) return;
      loop.current = startLoop(context.current, decoded(context.current, bytes), side.current, playerVolume());
      pending.current = 0;
      setPhase("playing");
    } catch (cause) {
      if (pending.current !== request) return;
      pending.current = 0;
      setError(cause);
      setPhase("idle");
    }
  }

  function select(next: Mode) {
    side.current = next;
    setMode(next);
    loop.current?.select(next);
  }

  const playing = phase === "playing";
  return <div className="master-preview">
    <div className="master-result-listen">
      <button type="button" className="sek" disabled={playing ? false : disabled || phase === "loading"} onClick={playing ? stop : () => void play()}>
        {t(playing ? "master_preview_stop" : phase === "loading" ? "master_preview_loading" : "master_preview")}
      </button>
      <MasterChoice layout="compact" legend={t("master_version")} value={mode}
        options={[{ value: "before", label: t("master_original") }, { value: "after", label: t("master_master") }]} onChange={select} />
    </div>
    <p className="small">{t("master_preview_hint")}</p>
    {error != null && <ErrorState error={error} />}
  </div>;
}

/** The sample rate as u32, then both versions as paired float32 stereo frames. */
function decoded(context: AudioContext, bytes: ArrayBuffer) {
  const buffers = decodePairs(context, bytes.slice(4), new DataView(bytes).getUint32(0, true));
  if (!buffers) throw new Error("master_preview_failed");
  return buffers;
}
