import { useEffect, useEffectEvent, useId, useRef, useState, type RefObject } from "react";
import { backend } from "../backend";
import { startLoop, type Loop, type Mode } from "../react/audio/ab-loop";
import { useI18n } from "../react/i18n";
import { playerVolume, usePlayer } from "../react/player";
import { ErrorState } from "../react/ui";
import type { Song } from "../types";
import type { Deck } from "./deck";
import { MasterChoice } from "./MasterChoice";
import { MasterInfo } from "./MasterInfo";
import { LivePreview } from "./live/LivePreview";
import type { MasterEffect } from "./effect/types";
import type { LiveInsert } from "./effect/useLiveInsert";
import { decodeMasterPreview } from "./preview-packet";
import type { PreviewOutput } from "./output-level";
import type { MasterOptions, MasterPart, MasterTreatment } from "./types";

interface Props {
  song: Song; options: MasterOptions; effect?: MasterEffect; disabled: boolean; onPeaks: (peaks: number[]) => void;
  output: RefObject<PreviewOutput>; deck: Deck | null; proposal?: MasterTreatment; separable: boolean; measuring: boolean;
  insert: LiveInsert;
}

/** Keep the rendered comparison available for precise level matching. */
export function MasterPreview(props: Props) {
  const { t } = useI18n(), hint = useId();
  const [matchLoudness, setMatchLoudness] = useState(false);
  const { deck, disabled, measuring, proposal, options, insert } = props;
  const { live } = insert;
  const enabled = deck && live && !disabled;
  return <div className="master-preview">
    {deck && <span className="master-live-switch">
      <button type="button" className="sek" aria-pressed={live} disabled={disabled}
        aria-describedby={hint} onClick={() => void insert.toggle()}>Live</button>
      <MasterInfo id={hint} label="Live" text={t(live ? "master_live_hint" : "master_preview_hint")} />
    </span>}
    {enabled ? <LivePreview {...props} deck={deck} route={insert.route}
      matchLoudness={matchLoudness} onMatch={setMatchLoudness} />
      : <RenderedPreview {...props} disabled={disabled || measuring || (options.tracks && !proposal)} />}
  </div>;
}

/**
 * Every preview gets its own, ever growing number, so stopping one never cancels a newer one. The backend refuses
 * numbers below the newest it saw, so they start at the clock and keep growing across reloads of the window.
 */
let requests = Date.now();

/**
 * Hear the loudest passage or the ending with the current settings, switchable against the original at the same loudness.
 * It pauses the player, at the listener's volume, and gives way when the player starts, the settings change
 * or a master begins.
 */
function RenderedPreview({ song, options, effect, disabled, onPeaks, output }: Props) {
  const { t } = useI18n(), player = usePlayer();
  const context = useRef<AudioContext>(null), loop = useRef<Loop>(null), pending = useRef(0), side = useRef<Mode>("after");
  const meter = useRef<ReturnType<typeof setInterval>>(undefined);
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
    output.current = null;
    if (meter.current !== undefined) {
      clearInterval(meter.current);
      meter.current = undefined;
      onPeaks([]);
    }
    if (pending.current) void backend.cancelMasterPreview(pending.current).catch(() => {});
    pending.current = 0;
    loop.current?.stop();
    loop.current = null;
    setPhase("idle");
  }

  async function play(part: MasterPart) {
    const request = ++requests;
    pending.current = request;
    setPhase("loading");
    setError(null);
    if (player.playing && player.song) player.play(player.song);
    try {
      context.current ??= new AudioContext();
      const [, bytes] = await Promise.all([context.current.resume(), backend.previewMaster(song.id, options, part, request, effect)]);
      if (pending.current !== request) return;
      const { buffers, peaks } = decodeMasterPreview(context.current, bytes);
      const playing = startLoop(context.current, buffers, side.current, playerVolume());
      loop.current = playing;
      output.current = () => {
        const buffer = buffers[side.current === "before" ? 0 : 1];
        return { buffer, time: playing.elapsed(), gain: 1, loop: true };
      };
      if (peaks) meter.current = setInterval(() => onPeaks(peaks(playing.elapsed())), 40);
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
  return <>
    <div className="master-result-listen">
      <button type="button" className="sek" disabled={playing ? false : disabled || phase === "loading"} onClick={playing ? stop : () => void play("loudest")}>
        {t(playing ? "master_preview_stop" : phase === "loading" ? "master_preview_loading" : "master_preview")}
      </button>
      <button type="button" className="sek" disabled={disabled || phase === "loading"} onClick={() => { stop(); void play("ending"); }}>
        {t("master_preview_end")}
      </button>
      <MasterChoice layout="compact" legend={t("master_version")} value={mode} disabled={disabled}
        options={[{ value: "before", label: t("master_original") }, { value: "after", label: t("master_master") }]} onChange={select} />
    </div>
    {error != null && <ErrorState error={error} />}
  </>;
}
