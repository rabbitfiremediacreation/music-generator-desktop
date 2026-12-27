import { createContext, useCallback, useContext, useEffect, useEffectEvent, useLayoutEffect, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { createPortal } from "react-dom";
import type { Song } from "../types";
import { audioTime } from "../song-result";
import { backend } from "../backend";
import { Deck } from "../mastering/deck";
import { playsMaster, sameVersions } from "../mastering/playback";
import { subscribeTheme } from "../desktop-theme";
import { useI18n } from "./i18n";
import { decodeWaveform } from "./waveform-channels";

type WaveformColors = { waveColor: string; progressColor: string };
type PlaybackRange = [start: number, end: number];
interface Moment { position: number; playing: boolean }
/** What became of the wish to hear a version. A newer wish or another song drops it. */
export type Outcome = "heard" | "dropped" | "failed";
interface Wish { song: Song; outcome: Promise<Outcome> }
interface InlinePlayer { target: HTMLDivElement; song: Song; onDeck?: (deck: Deck | null) => void }

interface Waveform {
  loadBlob(blob: Blob, channels?: Float32Array[]): Promise<void>; play(start?: number, end?: number): Promise<void>; pause(): void; playPause(): Promise<void>;
  destroy(): void; on(event: string, callback: (error?: Error) => void): () => void; setVolume(volume: number): void;
  getCurrentTime(): number; getDuration(): number; getDecodedData(): AudioBuffer | null;
  isPlaying(): boolean; setTime(seconds: number): void;
  setOptions(options: WaveformColors): void;
}
declare global { interface Window { WaveSurfer: {create(options: Record<string, unknown>): Waveform} } }

function waveformColors(): WaveformColors {
  const css = getComputedStyle(document.documentElement);
  return {
    waveColor: css.getPropertyValue("--theme-wave").trim() || css.getPropertyValue("--border").trim() || "#2a2e38",
    progressColor: css.getPropertyValue("--accent2").trim() || "#d1a75c",
  };
}

function saved<T>(key: string, fallback: T): T {
  try { return JSON.parse(localStorage.getItem(key) ?? "null") ?? fallback; } catch { return fallback; }
}
/** Volume the listener chose, also for players outside the footer. */
export function playerVolume(): number {
  const volume = saved<unknown>("volume", 1);
  if (saved<number>("muted", 0) === 1) return 0;
  return typeof volume === "number" && Number.isFinite(volume) ? Math.max(0, Math.min(1, volume)) : 1;
}
const PlayerContext = createContext<{
  song: Song | null; heard: Song | null; hear: (song: Song) => Promise<Outcome>; reload: (song: Song) => Promise<Outcome>; playing: boolean; played: Set<string>; range?: PlaybackRange;
  loop?: PlaybackRange; setLoop: (range?: PlaybackRange) => void;
  play: (song: Song, range?: PlaybackRange) => void; clear: (id: string) => void;
  selectedSongId: string | null; selectSong: (id: string | null) => void;
  inline: InlinePlayer | null; setInline: React.Dispatch<React.SetStateAction<InlinePlayer | null>>; cue: (song: Song, monitor: boolean) => void;
  loadRevision: React.RefObject<number>;
  wish: React.RefObject<Wish | null>; settle: React.RefObject<(outcome: Outcome) => void>;
  playback: React.RefObject<"loading" | "ready" | "error">;
  engine: React.RefObject<Waveform | null>; deck: React.RefObject<Deck | null>; resume: React.RefObject<Moment | null>; setPlaying: (value: boolean) => void; error: string; setError: (error: string) => void;
} | null>(null);

export function PlayerProvider({ children }: { children: ReactNode }) {
  const [song, setSong] = useState<Song | null>(null), [playing, setPlaying] = useState(false), [error, setError] = useState("");
  const [heard, setHeard] = useState<Song | null>(null);
  const [inline, setInline] = useState<InlinePlayer | null>(null);
  const [selectedSongId, selectSong] = useState<string | null>(null);
  const [range, setRange] = useState<PlaybackRange>(), [loop, setLoop] = useState<PlaybackRange>();
  const [played, setPlayed] = useState(() => {
    const value=saved<unknown>("played",[]);
    return new Set<string>(Array.isArray(value)?value.filter((id):id is string=>typeof id==="string"):[]);
  });
  const engine = useRef<Waveform | null>(null);
  const wish = useRef<Wish | null>(null), settle = useRef<(outcome: Outcome) => void>(() => {}), loadRevision = useRef(0);
  const deck = useRef<Deck | null>(null), resume = useRef<Moment | null>(null);
  const playback = useRef<"loading" | "ready" | "error">("loading");
  const load = useCallback((next: Song) => {
    loadRevision.current++;
    playback.current = "loading"; resume.current = null;
    settle.current("dropped");
    const outcome = new Promise<Outcome>(resolve => { settle.current = resolve; });
    wish.current = { song: next, outcome };
    engine.current?.pause(); setPlaying(false); setError(""); setSong({ ...next }); setHeard(next);
    return outcome;
  }, []);
  const cue = useCallback((next: Song, monitor: boolean) => {
    const previous = wish.current?.song;
    if (previous && !monitor) return;
    if (previous?.id === next.id && previous.file === next.file) {
      if (deck.current || next.master?.result) return;
      const current = engine.current;
      const moment = current && playback.current === "ready"
        ? { position: current.getCurrentTime(), playing: current.isPlaying() } : resume.current;
      void load(next);
      resume.current = moment;
      return;
    }
    setRange(undefined);
    setLoop(undefined);
    void load(next);
    resume.current = { position: 0, playing: false };
  }, [load]);
  const play = useCallback((next: Song, range?: PlaybackRange) => {
    setRange(range);
    const loaded = wish.current?.song;
    if (!playing || next.id !== loaded?.id) selectSong(next.id);
    if (!played.has(next.id)) {
      setPlayed(previous => { const updated = new Set(previous).add(next.id); try { localStorage.setItem("played", JSON.stringify([...updated])); } catch { /* Playback remains available without storage. */ } return updated; });
    }
    if (loaded?.id === next.id && loaded.file === next.file && playback.current !== "error") {
      if (playback.current === "ready") {
        const instance = engine.current;
        if (!instance) return;
        const version = loadRevision.current;
        const action = range ? instance.play(...range) : instance.playPause();
        void action.catch(cause => {
          if (version !== loadRevision.current) return;
          playback.current = "error"; engine.current?.pause(); setPlaying(false); setError(String(cause));
        });
      } else if (resume.current?.playing === false) resume.current = { ...resume.current, playing: true };
      return;
    }
    setLoop(undefined); void load(next);
  }, [playing, played, load]);
  /** Load another state of the same song and continue at the same position. */
  const reload = useCallback((next: Song) => {
    const instance = engine.current;
    const moment = instance && playback.current === "ready" ? { position: instance.getCurrentTime(), playing: instance.isPlaying() } : resume.current;
    const outcome = load(next);
    resume.current = moment;
    return outcome;
  }, [load]);
  /**
   * Continue with another version of the loaded song. Only a song that had no master before has to load again.
   * Repeating a wish shares its outcome. A song that is not loaded counts as heard, since nothing else plays instead.
   */
  const hear = useCallback((next: Song): Promise<Outcome> => {
    const last = wish.current;
    if (last?.song.id !== next.id) return Promise.resolve("heard");
    if (sameVersions(next, last.song)) return last.outcome;
    if (!deck.current || playback.current !== "ready") return reload(next);
    const mine: Wish = { song: next, outcome: deck.current.hear(next).then(heard => {
      if (!heard || wish.current !== mine) return "dropped";
      setHeard(next);
      return "heard";
    }, () => wish.current === mine ? "failed" : "dropped") };
    wish.current = mine;
    return mine.outcome;
  }, [reload]);
  const clear = useCallback((id: string) => {
    selectSong(selected => selected === id ? null : selected);
    if (wish.current?.song.id !== id) return;
    loadRevision.current++; settle.current("dropped"); wish.current = null; engine.current?.pause();
    setSong(null); setHeard(null); setPlaying(false); setError("");
  }, []);
  return <PlayerContext.Provider value={{ song, heard, hear, reload, loop, setLoop, playing, played, play, range, clear, selectedSongId, selectSong, loadRevision, wish, settle, playback, engine, deck, resume, setPlaying, error, setError, inline, setInline, cue }}>{children}</PlayerContext.Provider>;
}
export function usePlayer() {
  const player = useContext(PlayerContext);
  if (!player) throw new Error("PlayerProvider missing");
  return player;
}

/** Place the existing transport in a modal without remounting its audio engine. */
export function InlineSongPlayer({ song, onDeck }: Omit<InlinePlayer, "target">) {
  const { setInline } = usePlayer();
  const target = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const element = target.current;
    if (!element) return;
    setInline({ target: element, song, onDeck });
    return () => setInline(current => current?.target === element ? null : current);
  }, [setInline, song, onDeck]);
  return <div className="inline-song-player" ref={target} />;
}

/**
 * Keep playback across route changes; isolate each song's media events and pending reads.
 * Children appear below the waveform and can rely on a loaded engine.
 */
export function Player({ mixerOpen = false, children }: { mixerOpen?: boolean; children?: ReactNode }) {
  const { t } = useI18n();
  const { song, heard, playing, play, range, playback, engine, deck, resume, settle, loadRevision: sequence, setPlaying, error, setError, inline, cue } = usePlayer();
  const waveform = useRef<HTMLDivElement>(null), footer = useRef<HTMLElement>(null);
  const home = useRef<HTMLDivElement>(null);
  const [host] = useState(() => document.createElement("div"));
  const [time, setTime] = useState("0:00 / 0:00");
  const [volume, setVolume] = useState(() => {
    const value=saved<unknown>("volume",1);
    return typeof value==="number"&&Number.isFinite(value)?Math.max(0,Math.min(1,value)):1;
  });
  const [muted, setMuted] = useState(() => saved<number>("muted", 0) === 1);
  const [loaded, setLoaded] = useState<Song | null>(null);
  const active = song !== null;
  const embedded = inline !== null;
  const shown = inline?.song ?? song;
  const showingLoadedSong = shown?.id === song?.id;
  const audible = showingLoadedSong && playing;
  useLayoutEffect(() => {
    (inline?.target ?? home.current)?.appendChild(host);
    return () => host.remove();
  }, [host, inline?.target]);
  useEffect(() => { if (inline) cue(inline.song, !!inline.onDeck); }, [cue, inline]);
  const onDeck = inline?.onDeck;
  useEffect(() => {
    if (!onDeck || !showingLoadedSong || loaded !== song || !deck.current) return;
    onDeck(deck.current);
    return () => onDeck(null);
  }, [deck, loaded, song, onDeck, showingLoadedSong]);
  const wantsMonitor = useEffectEvent(() => showingLoadedSong && !!onDeck);
  /** Start a song, or continue one that was loaded again. Within a range it still stops at the end of that range. */
  const playLoaded = useEffectEvent(async (instance: Waveform) => {
    const moment = resume.current, [start, end] = range ?? [];
    resume.current = null;
    if (moment) instance.setTime(moment.position);
    if (mixerOpen || moment?.playing === false) return;
    const within = !moment || (start !== undefined && end !== undefined && start <= moment.position && moment.position < end);
    await instance.play(moment ? undefined : start, within ? end : undefined);
  });
  useEffect(() => {
    if (!song || !waveform.current) return;
    const loadSequence = sequence;
    const version = ++loadSequence.current;
    setTime("0:00 / 0:00");
    const versions = song.master?.result || wantsMonitor() ? new Deck(version => backend.songAudio(song.id, version.master)) : null;
    deck.current = versions;
    const instance = window.WaveSurfer.create({ container: waveform.current, height:44, barWidth:2, barGap:1, barRadius:2,
      // WebKitGTK media-element seeks can jump to the wrong position in blob-backed songs.
      backend: /Linux/i.test(navigator.userAgent) ? "WebAudio" : "MediaElement",
      ...(versions && { media: versions }),
      ...waveformColors(), cursorWidth:0 });
    engine.current = instance;
    const stopTheme = subscribeTheme(() => instance.setOptions(waveformColors()));
    const fail = (cause: unknown) => {
      if (version !== sequence.current) return;
      loadSequence.current++; playback.current = "error"; settle.current("failed");
      instance.pause(); setPlaying(false); setError(String(cause));
    };
    const update = () => setTime(`${audioTime(instance.getCurrentTime())} / ${audioTime(instance.getDuration())}`);
    // A media error can leave WaveSurfer's load promise waiting for metadata forever.
    const offs = [instance.on("timeupdate", update), instance.on("ready", update), instance.on("play", () => setPlaying(true)), instance.on("pause", () => setPlaying(false)), instance.on("finish", () => setPlaying(false)), instance.on("error", fail)];
    // Binary IPC avoids asset URL/path and custom-protocol media loading differences on Windows.
    void backend.songAudio(song.id, playsMaster(song)).then(async bytes => {
      if (version !== sequence.current) return;
      const blob = new Blob([bytes]);
      const channels = await decodeWaveform(versions ? bytes.slice(0) : bytes);
      if (version !== sequence.current) return;
      await versions?.hear(song, bytes);
      if (version !== sequence.current) return;
      await instance.loadBlob(blob, channels);
      if (version !== sequence.current) return;
      playback.current = "ready"; settle.current("heard"); setLoaded(song);
      await playLoaded(instance);
    }).catch(fail);
    return () => { loadSequence.current++; stopTheme(); offs.forEach(off => off()); instance.destroy(); versions?.close(); engine.current = deck.current = null; };
  }, [song, engine, deck, sequence, playback, settle, setPlaying, setError]);
  useEffect(() => {
    if (!active || embedded || !footer.current) return;
    const resize = new ResizeObserver(() => document.documentElement.style.setProperty("--player-h", `${footer.current?.offsetHeight ?? 0}px`));
    resize.observe(footer.current);
    return () => { resize.disconnect(); document.documentElement.style.removeProperty("--player-h"); };
  }, [active, embedded]);
  useEffect(() => {
    engine.current?.setVolume(muted ? 0 : volume);
    try {localStorage.setItem("volume", String(volume)); localStorage.setItem("muted", muted ? "1" : "0");} catch { /* Audio does not depend on saved preferences. */ }
  }, [volume, muted, song, engine]);
  useEffect(() => {
    if (mixerOpen) { engine.current?.pause(); setPlaying(false); }
  }, [mixerOpen, engine, setPlaying]);
  useEffect(() => {
    if (mixerOpen) return;
    const keyboard = (event: KeyboardEvent) => {
      const target = event.target instanceof Element ? event.target : null;
      if (!event.defaultPrevented && event.code === "Space" && active && !target?.closest('input,textarea,select,button,summary,[role="button"],dialog,[contenteditable="true"]')) {
        event.preventDefault(); if (heard) play(heard);
      }
    };
    document.addEventListener("keydown", keyboard);
    return () => document.removeEventListener("keydown", keyboard);
  }, [active, mixerOpen, heard, play]);
  return <><div className="player-home" ref={home} />{createPortal(<footer id="player" ref={footer} hidden={!shown}>
    <div className="player-in">
      <button id="playBtn" type="button" className="aktion round" aria-label={t(audible ? "pause" : "play")} onClick={() => {
        const next = showingLoadedSong ? heard ?? shown : shown;
        if (next) play(next);
      }}>{audible ? "❚❚" : "▶"}</button>
      <div className="pmeta"><div id="pTitle" title={`Seed ${shown?.seed ?? ""}`}>{shown?.title || shown?.caption}</div>
        <div id="waveform" ref={waveform} className={showingLoadedSong ? undefined : "waveform-unloaded"} />
        {!embedded && loaded === song && children}
      </div>
      <span id="pTime" className="time">{showingLoadedSong ? time : "0:00 / 0:00"}</span>
      <div className="vol" id="vol" data-level={muted || volume === 0 ? "off" : volume < .5 ? "low" : "high"} style={{"--v":volume} as CSSProperties}>
        <button type="button" id="volBtn" className="sek icon" title={t(muted ? "unmute":"mute")} aria-label={t(muted ? "unmute":"mute")}
          onClick={() => {setMuted(!muted); if (muted && volume === 0) setVolume(.5);}}>
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="1.8" aria-hidden="true"><path d="M4 9v6h4l5 4V5L8 9H4z"/><path className="w1" d="M16 9a3.5 3.5 0 0 1 0 6"/><path className="w2" d="M18.5 6.5a7 7 0 0 1 0 11"/><path className="mx" d="M17 9l5 6M22 9l-5 6"/></svg>
        </button>
        <input id="volRange" type="range" min="0" max="100" step="1" value={Math.round(volume * 100)} aria-label={t("volume")} aria-valuetext={`${Math.round(volume * 100)} %`}
          onChange={event => {setVolume(Number(event.target.value)/100); setMuted(false);}} />
      </div>
    </div>{error && showingLoadedSong && <p className="err" role="alert">{t("error")}: {error}</p>}
  </footer>, host)}</>;
}
