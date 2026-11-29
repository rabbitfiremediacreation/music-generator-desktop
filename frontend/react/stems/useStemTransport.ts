import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { defaultMix, defaultTrack, type StemMix, type StemProject } from "../../stems";
import { mapFxSlots } from "../../stem-returns";
import { createTransport, type AudioGraph } from "./audio-graph";
import { StemAssets } from "./stem-assets";
import type { StereoEnvelope } from "./stereo-envelope";
import type { Pcm, Position, TransportMessage } from "./transport-core";

interface Controller {
  context: AudioContext;
  graph?: AudioGraph;
  assets: StemAssets;
  initialized: Promise<void>;
  ready: boolean;
  reload: number;
}
interface PlayIntent { playing: boolean; revision: number }
export interface TransportStore {
  subscribe: (listener: () => void) => () => void;
  getPosition: () => Position;
}

const empty: Position = {
  frame: 0, playing: false, playRevision: 0, peaks: [], master: 0, stereo: [], masterStereo: [0, 0],
  reduction: [], masterReduction: 0,
  returnStereo: mapFxSlots(() => [0, 0]), returnReduction: mapFxSlots(() => 0),
};

export type MixerTransport = ReturnType<typeof useStemTransport>;

export function useStemTransport(
  id: string, { frames, rate }: Pick<StemProject, "frames" | "rate">, mix: StemMix, songAudio?: Pcm, visible = true, audition?: string,
) {
  const monitor = useMemo(() => {
    if (!audition || !mix.tracks.some(track => track.role === audition)) return mix;
    return {
      ...defaultMix({ roles: [], frames }),
      first: mix.first, end: mix.end, looping: mix.looping,
      tracks: mix.tracks.map(track => ({
        ...defaultTrack(track.role), replacement: track.replacement, solo: track.role === audition,
      })),
    };
  }, [audition, frames, mix]);
  const control = useRef<Controller | null>(null);
  const mixRef = useRef(monitor);
  const position = useRef(empty);
  const listeners = useRef(new Set<() => void>());
  const monitoring = useRef({ original: false, mono: false });
  const playIntent = useRef<PlayIntent>({ playing: false, revision: 0 });
  const [restart, setRestart] = useState(0);
  const [reload, setReload] = useState(0);
  const [readyKey, setReadyKey] = useState<string>();
  const [missing, setMissing] = useState<Record<string, unknown>>({});
  const [error, setError] = useState<unknown>(null);
  const [waveforms, setWaveforms] = useState<Record<string, StereoEnvelope>>({});
  const assetKey = JSON.stringify(mix.tracks.map(track => track.replacement ?? track.role));

  const publish = useCallback((value: Position) => {
    position.current = value;
    for (const listener of listeners.current) listener();
  }, []);
  const subscribe = useCallback((listener: () => void) => {
    listeners.current.add(listener);
    return () => { listeners.current.delete(listener); };
  }, []);
  const getPosition = useCallback(() => position.current, []);
  const send = useCallback((message: TransportMessage) => control.current?.graph?.send(message), []);
  const retry = useCallback(() => {
    if (control.current?.graph) setReload(value => value + 1);
    else setRestart(value => value + 1);
  }, []);

  const resume = useCallback(async (active: Controller, intent: PlayIntent) => {
    try {
      await active.context.resume();
      if (control.current === active && playIntent.current === intent) {
        active.graph?.send({ type: "play", playing: true, revision: intent.revision });
      }
    } catch {
      if (control.current === active && playIntent.current === intent) {
        playIntent.current = { ...intent, playing: false };
        setError(new Error("stem_audio_unavailable"));
      }
    }
  }, []);
  const pause = useCallback(() => {
    const intent = { playing: false, revision: playIntent.current.revision + 1 };
    playIntent.current = intent;
    send({ type: "play", playing: false, revision: intent.revision });
    const active = control.current;
    if (active) suspend(active.context);
    publish({ ...position.current, playing: false });
  }, [publish, send]);
  const play = useCallback((playing: boolean) => {
    if (!playing) { pause(); return; }
    if (!visible) return;
    const active = control.current;
    const intent = { playing, revision: playIntent.current.revision + 1 };
    playIntent.current = intent;
    if (active?.ready) void resume(active, intent);
  }, [pause, resume, visible]);

  useLayoutEffect(() => {
    const changed = monitor.first !== mixRef.current.first || monitor.end !== mixRef.current.end;
    mixRef.current = monitor;
    const current = position.current;
    if (current.frame < monitor.first || current.frame > monitor.end || (changed && current.frame === monitor.end)) {
      publish({ ...current, frame: monitor.first });
    }
    send({ type: "mix", mix: monitor });
  }, [monitor, publish, send]);

  useEffect(() => {
    setReadyKey(undefined); setError(null); setMissing({}); setWaveforms({});
    let context: AudioContext;
    try {
      context = new AudioContext({ sampleRate: rate });
    } catch {
      setError(new Error("stem_audio_unavailable"));
      return;
    }
    suspend(context);
    const project = { frames, rate };
    const assets = new StemAssets(id, project, (asset, pcm) => send({ type: "audio", asset, pcm }), songAudio);
    const initialized = createTransport(context, project, value => {
      if (control.current !== active || value.playRevision !== playIntent.current.revision) return;
      const intent = playIntent.current;
      if (!value.playing && intent.playing) {
        playIntent.current = { ...intent, playing: false };
        suspend(context);
      }
      publish(value.playing && !intent.playing ? { ...value, playing: false } : value);
    }).then(graph => {
      if (control.current !== active) {
        graph.dispose();
        return;
      }
      active.graph = graph;
      graph.send({ type: "mix", mix: mixRef.current });
      graph.send({ type: "seek", frame: position.current.frame });
      graph.send({ type: "mono", mono: monitoring.current.mono });
    });
    const active: Controller = { context, assets, initialized, ready: false, reload: 0 };
    control.current = active;
    return () => {
      control.current = null;
      assets.dispose();
      active.graph?.dispose();
      void context.close().catch(() => {});
    };
  }, [id, frames, rate, songAudio, restart, publish, send]);

  useEffect(() => {
    const active = control.current;
    if (!active) return;
    setReadyKey(undefined); setError(null);
    let current = true;
    const tracks = JSON.parse(assetKey) as string[];
    const retried = active.reload !== reload;
    active.reload = reload;
    async function load(controller: Controller) {
      if (!controller.graph) await controller.initialized;
      if (!current) return;
      const results = await controller.assets.update(new Set(["original", ...tracks]), retried);
      if (!current) return;

      const failures: Record<string, unknown> = {};
      const envelopes: Record<string, StereoEnvelope> = {};
      for (const [asset, result] of results) {
        if ("error" in result) failures[asset] = result.error;
        else envelopes[asset] = result.waveform;
      }
      setMissing(failures);
      setWaveforms(envelopes);
      const mixUnavailable = tracks.length > 0 && tracks.every(asset => failures[asset]);
      if (failures.original && mixUnavailable) throw new Error("stem_asset_missing");
      controller.graph?.send({ type: "compare", original: !songAudio && !failures.original && (monitoring.current.original || mixUnavailable) });
      const wasReady = controller.ready;
      controller.ready = true;
      setReadyKey(assetKey);
      const intent = playIntent.current;
      if (!wasReady && intent.playing) void resume(controller, intent);
    }
    void load(active).catch(cause => {
      if (!current) return;
      active.ready = false;
      pause();
      setError(cause);
    });
    return () => { current = false; };
  }, [id, frames, rate, songAudio, restart, assetKey, reload, resume, pause]);

  useEffect(() => { if (!visible) pause(); }, [visible, pause]);

  const seek = useCallback((frame: number) => {
    publish({ ...position.current, frame });
    send({ type: "seek", frame });
  }, [publish, send]);
  const compare = useCallback((original: boolean) => {
    monitoring.current.original = original;
    send({ type: "compare", original });
  }, [send]);
  const setMono = useCallback((mono: boolean) => {
    monitoring.current.mono = mono;
    send({ type: "mono", mono });
  }, [send]);
  return { subscribe, getPosition, ready: readyKey === assetKey && !error, error, missing, waveforms, retry, play, seek, compare, setMono };
}

function suspend(context: AudioContext) {
  void context.suspend().catch(() => {});
}
