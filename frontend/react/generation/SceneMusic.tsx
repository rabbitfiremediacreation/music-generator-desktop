import { useRef, useState } from "react";
import type { MusicSuggestion } from "../../types";
import { useI18n } from "../i18n";
import { SceneIdeas } from "./SceneIdeas";
import { ACCEPT_IMAGES, MAX_FRAMES, prepareFrame } from "./scene-images";
import "./scene-music.css";

interface Props {
  id: string;
  duration: number;
  disabled: boolean;
  onApply: (idea: MusicSuggestion) => void;
}

interface Frame { id: number; jpeg: string }

/** Order a few stills of a scene and turn them into music suggestions. */
export function SceneMusic({ id, duration, disabled, onApply }: Props) {
  const { t } = useI18n();
  const nextId = useRef(0);
  const [frames, setFrames] = useState<Frame[]>([]);
  const [preparing, setPreparing] = useState(false);
  const [error, setError] = useState("");

  async function add(files: File[]) {
    if (!files.length) return;
    if (files.length + frames.length > MAX_FRAMES) { setError("vision_invalid_request"); return; }
    setPreparing(true);
    setError("");
    try {
      const next = [...frames];
      for (const file of files) next.push({ id: nextId.current++, jpeg: await prepareFrame(file) });
      setFrames(next);
    } catch { setError("vision_invalid_frame"); }
    finally { setPreparing(false); }
  }
  function change(index: number, step: number) {
    const next = [...frames];
    const [frame] = next.splice(index, 1);
    if (step) next.splice(index + step, 0, frame);
    setFrames(next);
    setError("");
  }
  return <div id={id} className="scene-picker">
    <p className="small">{t("vision_hint")}</p>
    <fieldset disabled={disabled || preparing}>
      <ol className="scene-frames">{frames.map((frame, i) => <li key={frame.id}>
        <img src={`data:image/jpeg;base64,${frame.jpeg}`} alt={`${i + 1}`} />
        <div>
          <button type="button" disabled={!i} aria-label={`${t("vision_earlier")} · ${i + 1}`} onClick={() => change(i, -1)}>←</button>
          <button type="button" disabled={i === frames.length - 1} aria-label={`${t("vision_later")} · ${i + 1}`} onClick={() => change(i, 1)}>→</button>
          <button type="button" aria-label={`${t("model_remove")} · ${i + 1}`} onClick={() => change(i, 0)}>×</button>
        </div>
      </li>)}</ol>
      {frames.length < MAX_FRAMES && <label className="scene-select">
        <input className="sr-only" type="file" accept={ACCEPT_IMAGES} multiple
          onChange={event => { void add(Array.from(event.target.files ?? [])); event.target.value = ""; }} />
        {t("vision_pick")}
      </label>}
    </fieldset>
    {error && <p className="setup-error" role="alert">{t(error)}</p>}
    {frames.length > 0 && <SceneIdeas key={`${duration}:${frames.map(frame => frame.id).join()}`}
      frames={frames.map(frame => frame.jpeg)} duration={duration} disabled={disabled || preparing} onApply={onApply} />}
  </div>;
}
