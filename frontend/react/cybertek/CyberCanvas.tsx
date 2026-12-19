import { useEffect, useEffectEvent, useRef, useState, useSyncExternalStore } from "react";
import { SceneClock } from "../../cybertek/scene-clock";
import { curvePoints, readCurve } from "../../cybertek/fft";
import { fadeColors, readSceneColors, type SceneColors } from "../../cybertek/scene-colors";
import { SceneRenderer } from "../../cybertek/scene-renderer";
import { currentCyberSettings, hasFourColors, nextCharacter, nextColorTurn, nextScene, showColorTurn, subscribeCyberSettings } from "../../cybertek/settings";
import { bandCount, readSpectrum } from "../../cybertek/spectrum";
import { usePlayer } from "../player";
import { useMediaQuery } from "./useMediaQuery";
import { useRotation } from "./useRotation";

const bandFallPerSecond = 5;

/** Animated background of the CyberTek theme. Without WebGL 2 the still CSS background stays visible. */
export default function CyberCanvas() {
  const settings = useSyncExternalStore(subscribeCyberSettings, currentCyberSettings);
  const reducedMotion = useMediaQuery("(prefers-reduced-motion: reduce)");
  const { engine, playing, song } = usePlayer();
  const canvas = useRef<HTMLCanvasElement>(null);
  const clock = useRef<SceneClock>(null);
  const renderer = useRef<SceneRenderer>(null);
  const [bands] = useState(() => ({ heard: new Float32Array(bandCount), shown: new Float32Array(bandCount) }));
  const [curve] = useState(() => new Float32Array(curvePoints));
  const [contextRevision, setContextRevision] = useState(0);
  const [ready, setReady] = useState(false);
  const motion = reducedMotion ? "off" : settings.motion;
  const still = motion === "off";
  const scene = useRotation(settings.scene, nextScene, still ? "off" : settings.sceneRotation, song?.id);
  const character = useRotation(settings.character, nextCharacter, still ? "off" : settings.rotation, song?.id);
  const colorTurn = useRotation(0, nextColorTurn, still || !hasFourColors(settings.palette) ? "off" : settings.colorRotation, song?.id);

  /** The bands rise with the music at once and fall slowly, like a meter. Returns the exact curve, or null without music. */
  function listen(elapsed: number) {
    const audio = playing && !still && settings.effects.includes("music") ? engine.current?.getDecodedData() : null;
    if (audio) {
      readSpectrum(audio, engine.current!.getCurrentTime(), bands.heard);
      readCurve(audio, engine.current!.getCurrentTime(), curve);
    } else bands.heard.fill(0);
    const keep = still ? 0 : Math.exp(-elapsed * bandFallPerSecond);
    bands.shown.forEach((value, index) => { bands.shown[index] = Math.max(bands.heard[index], value * keep); });
    return audio ? curve : null;
  }

  const colors = useRef<{ shown: SceneColors; target: SceneColors }>(null);
  const draw = useEffectEvent((seconds: number, elapsed: number) => {
    const heard = listen(elapsed);
    const { shown, target } = colors.current ?? { shown: readSceneColors(), target: readSceneColors() };
    colors.current = { shown: still ? target : fadeColors(shown, target, elapsed), target };
    const covered = parseFloat(document.documentElement.style.getPropertyValue("--player-h")) || 0;
    renderer.current?.draw({ seconds, still, settings, colors: colors.current.shown, bands: bands.shown, curve: heard, covered });
  });

  useEffect(() => {
    const element = canvas.current!;
    // Computers without a graphics card keep the CSS background, because drawing on the CPU would slow down everything else.
    const gl = element.getContext("webgl2", {
      alpha: false, antialias: false, depth: false, powerPreference: "low-power", failIfMajorPerformanceCaveat: true,
    });
    if (!gl) return;
    const events = new AbortController();
    const release = () => {
      clock.current?.stop();
      renderer.current?.dispose();
      renderer.current = null;
    };
    element.addEventListener("webglcontextlost", event => {
      event.preventDefault();
      release();
      setReady(false);
    }, { signal: events.signal });
    element.addEventListener("webglcontextrestored", () => setContextRevision(revision => revision + 1), { signal: events.signal });
    try { renderer.current = new SceneRenderer(element, gl); }
    catch (error) { console.warn("CyberTek scene unavailable", error); }
    clock.current = new SceneClock(draw);
    const size = new ResizeObserver(() => clock.current?.redraw());
    size.observe(element);
    return () => {
      events.abort();
      size.disconnect();
      release();
    };
  }, [contextRevision]);

  useEffect(() => {
    const active = renderer.current;
    if (!active) return;
    let current = true;
    void active.load(scene, character).then(() => {
      if (!current) return;
      setReady(true);
      clock.current?.redraw();
    }, () => { /* The CSS background shows the same scene. */ });
    return () => { current = false; };
  }, [scene, character, contextRevision]);

  useEffect(() => {
    showColorTurn(colorTurn);
    if (colors.current) colors.current.target = readSceneColors();
    clock.current?.redraw();
  }, [settings, colorTurn]);

  useEffect(() => {
    if (!ready) return;
    const update = () => {
      if (document.hidden) clock.current?.stop();
      else clock.current?.run(motion);
    };
    update();
    document.addEventListener("visibilitychange", update);
    return () => { document.removeEventListener("visibilitychange", update); clock.current?.stop(); };
  }, [motion, ready, contextRevision]);

  return <canvas ref={canvas} className="cyber-canvas" data-ready={ready || undefined} aria-hidden="true"/>;
}
