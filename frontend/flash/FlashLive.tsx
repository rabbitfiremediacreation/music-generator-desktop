import { useEffect, useEffectEvent, useRef, useState } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { useI18n } from "../react/i18n";
import { playerVolume, usePlayer } from "../react/player";
import { audioTime, songDuration } from "../song-result";
import type { Song } from "../types";
import { flashApi } from "./api";
import { flashText } from "./messages";
import { PreviewPlayer } from "./preview-player";
import type { FlashControl } from "./types";
import "./flash.css";

const ended = ["stopped", "complete", "failed"];

/**
 * Listen to and control the song being generated. Ending the preview never touches the generation.
 * When the song is saved, the regular player continues at the position reached so far.
 */
export function FlashLive({ song }: { song: Song }) {
  const { t, language } = useI18n(), player = usePlayer();
  const text = flashText(language);
  const running = song.status === "running";
  const preview = useRef<PreviewPlayer | null>(null);
  const [listening, setListening] = useState(false), [position, setPosition] = useState(0);
  const [failure, setFailure] = useState<unknown>(null);
  const query = useQuery({
    queryKey: ["flash", "live", song.id], queryFn: flashApi.live, enabled: running, staleTime: 0, gcTime: 0,
    refetchInterval: running ? 700 : false,
  });
  const live = query.data?.song_id === song.id ? query.data : undefined;
  const control = useMutation({
    mutationFn: (action: FlashControl) => flashApi.control(song.id, action),
    onSettled: () => query.refetch(),
  });
  function stopListening() {
    preview.current?.close();
    preview.current = null;
    setListening(false);
  }
  function listen() {
    setFailure(null); setPosition(0);
    if (player.playing && player.song) player.play(player.song);
    preview.current = new PreviewPlayer(song.id, playerVolume(), error => { stopListening(); setFailure(error); });
    if (live) preview.current.update(live.frames, ended.includes(live.status));
    setListening(true);
  }
  /** Continue in the saved file, unless the song ended without one. */
  const handOver = useEffectEvent(() => {
    const reached = preview.current?.position ?? 0;
    stopListening();
    const duration = songDuration(song);
    if (song.status === "done" && duration && reached < duration) player.play(song, [reached, duration]);
  });
  const yieldToPlayer = useEffectEvent(stopListening);
  useEffect(() => { if (live) preview.current?.update(live.frames, ended.includes(live.status)); }, [live]);
  useEffect(() => { if (!running && listening) handOver(); }, [running, listening]);
  useEffect(() => { if (player.playing && preview.current) yieldToPlayer(); }, [player.playing]);
  useEffect(() => {
    if (!listening) return;
    const timer = setInterval(() => setPosition(preview.current?.position ?? 0), 500);
    return () => clearInterval(timer);
  }, [listening]);
  useEffect(() => () => preview.current?.close(), []);
  if (!running || !live) return null;
  const ready = live.frames / live.sample_rate;
  const paused = live.status === "paused", pausing = live.status === "pausing";
  const busy = control.isPending || pausing || live.keep;
  const state = live.keep ? text.live_stopping : pausing ? text.live_pausing : paused ? text.live_paused
    : ready > 0 ? text.live_ready(audioTime(ready)) : text.live_waiting;
  const error = failure ?? control.error;
  return <div className="flash-live" role="group" aria-label={text.live}>
    <p className="small"><span role="status">{state}</span>{listening && ` · ${text.live_position(audioTime(position))}`}</p>
    <div className="flash-live-actions">
      <button type="button" className="sek mini" disabled={!listening && ready === 0} aria-pressed={listening}
        onClick={() => listening ? stopListening() : listen()}>{listening ? text.listen_stop : text.listen}</button>
      <button type="button" className="sek mini" disabled={busy || !["running", "paused"].includes(live.status)}
        onClick={() => control.mutate(paused ? "resume" : "pause")}>{paused ? text.resume : text.pause}</button>
      <button type="button" className="sek mini" disabled={busy || ready === 0} onClick={() => control.mutate("stop_and_keep")}>{text.stop_keep}</button>
    </div>
    <p className="small">{text.discard_hint}</p>
    {error !== null && <p className="setup-error" role="alert">{modelErrorText(error, t)}</p>}
  </div>;
}
