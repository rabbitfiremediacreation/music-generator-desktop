import { useEffect, useEffectEvent, useRef, useState } from "react";
import { stemError } from "../../stems";
import { useI18n } from "../i18n";

type Mode = "before" | "after";
type Buffers = [AudioBuffer, AudioBuffer];
type Loop = ReturnType<typeof startLoop>;
export type AuditionLoader = () => Promise<ArrayBuffer>;

interface Player {
  context: AudioContext;
  buffers?: Buffers;
  loop?: Loop;
}

const lead = .020;

/** Decode the paired, interleaved float32 stereo before/after frames returned by audition commands. */
function decode(context: AudioContext, bytes: ArrayBuffer, rate: number): Buffers {
  const length = bytes.byteLength / 16;
  if (!Number.isInteger(length) || length < 1) throw new Error("stem_spectral_failed");
  const before = context.createBuffer(2, length, rate);
  const after = context.createBuffer(2, length, rate);
  const channels = [before.getChannelData(0), before.getChannelData(1), after.getChannelData(0), after.getChannelData(1)];
  const samples = new DataView(bytes);
  const fade = Math.max(1, Math.min(Math.round(.005 * rate), Math.floor(length / 4)));
  for (let frame = 0; frame < length; frame++) {
    const gain = Math.min(1, Math.min(frame, length - 1 - frame) / fade);
    for (let channel = 0; channel < channels.length; channel++) {
      channels[channel][frame] = gain * samples.getFloat32((frame * 4 + channel) * 4, true);
    }
  }
  return [before, after];
}

/** Run both versions on the same sample clock so A/B switches keep their position. */
function startLoop(context: AudioContext, buffers: Buffers, mode: Mode, start: number, offset = 0) {
  const nodes = buffers.map((buffer, index) => {
    const source = context.createBufferSource();
    const gain = context.createGain();
    const side = index === 0 ? "before" : "after";
    source.buffer = buffer;
    source.loop = true;
    gain.gain.value = mode === side ? 1 : 0;
    source.connect(gain);
    gain.connect(context.destination);
    if (offset > 0) source.start(start, offset); else source.start(start);
    return { source, gain, side };
  });
  const origin = start - offset;
  return {
    /** Loop position in seconds at context time `when`. */
    position(when: number) {
      const duration = buffers[0].duration;
      return ((when - origin) % duration + duration) % duration;
    },
    select(next: Mode) {
      for (const { gain, side } of nodes) gain.gain.setTargetAtTime(next === side ? 1 : 0, context.currentTime, .004);
    },
    stop(when?: number) {
      for (const { source, gain } of nodes) {
        if (when === undefined) source.stop(); else source.stop(when);
        source.disconnect();
        gain.disconnect();
      }
    },
  };
}

/**
 * Loop paired before/after audio from `load` with a sample-aligned A/B switch.
 * A new `load` while playing fetches the new audio and continues at the same loop position.
 */
export function AuditionLoop({ rate, load }: { rate: number; load?: AuditionLoader }) {
  const { t } = useI18n();
  const player = useRef<Player>(null);
  const side = useRef<Mode>("before");
  const revision = useRef(0);
  const [mode, setMode] = useState<Mode>("before");
  const [phase, setPhase] = useState<"idle" | "loading" | "playing">("idle");
  const [error, setError] = useState("");
  useEffect(() => () => {
    const active = player.current;
    player.current = null;
    if (active) void active.context.close().catch(() => {});
  }, []);

  const loaderChanged = useEffectEvent((next?: AuditionLoader) => {
    const active = player.current;
    if (!active) return;
    active.buffers = undefined;
    if (!active.loop) return;
    if (next) void refresh(active, next);
    else stop();
  });
  useEffect(() => loaderChanged(load), [load]);

  function select(next: Mode) {
    side.current = next;
    setMode(next);
    player.current?.loop?.select(next);
  }

  /** Fetch audio for `source`; a later request makes this one stale. */
  async function fetchBuffers(active: Player, source: AuditionLoader) {
    const current = ++revision.current;
    const [, bytes] = await Promise.all([active.context.resume(), source()]);
    if (player.current !== active || revision.current !== current) return undefined;
    active.buffers = decode(active.context, bytes, rate);
    return active.buffers;
  }

  async function refresh(active: Player, source: AuditionLoader) {
    try {
      const buffers = await fetchBuffers(active, source);
      const previous = active.loop;
      if (!buffers || !previous) return;
      const start = active.context.currentTime + lead;
      active.loop = startLoop(active.context, buffers, side.current, start, previous.position(start) % buffers[0].duration);
      previous.stop(start);
    } catch (cause) {
      if (player.current !== active) return;
      stop();
      setError(stemError(cause, t));
    }
  }

  async function play() {
    if (!load || phase !== "idle") return;
    setPhase("loading");
    setError("");
    let active = player.current;
    try {
      if (!active) {
        if (typeof AudioContext === "undefined") throw new Error("stem_audio_unavailable");
        active = { context: new AudioContext() };
        player.current = active;
      }
      const buffers = active.buffers ?? await fetchBuffers(active, load);
      if (player.current !== active || !buffers) return;
      active.loop = startLoop(active.context, buffers, side.current, active.context.currentTime + lead);
      setPhase("playing");
    } catch (cause) {
      if (player.current !== active) return;
      setError(stemError(cause, t));
      setPhase("idle");
    }
  }

  function stop() {
    revision.current++;
    const active = player.current;
    if (active) {
      active.loop?.stop();
      active.loop = undefined;
    }
    setPhase("idle");
  }

  return <div className="spectral-audition">
    <button type="button" className="sek" disabled={!load || phase === "loading"}
      onClick={phase === "playing" ? stop : () => void play()}>
      {t(phase === "playing" ? "stem_spectral_audition_stop" : phase === "loading" ? "stem_spectral_audition_loading" : "stem_spectral_audition")}
    </button>
    <div className="mixer-monitor" role="group" aria-label={t("stem_spectral_compare")}>
      {(["before", "after"] as const).map(option => <button type="button" key={option} disabled={!load}
        aria-pressed={mode === option} onClick={() => select(option)}>{t(`stem_spectral_${option}`)}</button>)}
    </div>
    {error && <p className="err" role="alert">{error}</p>}
  </div>;
}
