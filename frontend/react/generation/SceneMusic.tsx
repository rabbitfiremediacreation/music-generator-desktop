import { useQuery } from "@tanstack/react-query";
import { useId, useRef, useState } from "react";
import { backend } from "../../backend";
import { modelErrorText } from "../../expert-mode";
import type { MusicSuggestion } from "../../types";
import { useI18n } from "../i18n";
import { VisionModelCard } from "../models/VisionModelCard";
import { SceneIdeas } from "./SceneIdeas";
import { ACCEPT_IMAGES, MAX_FRAMES, prepareFrame } from "./scene-images";
import "./scene-music.css";

interface Props {
  duration: number;
  disabled: boolean;
  onApply: (idea: MusicSuggestion) => void;
}

export function SceneMusic(props: Props) {
  const { t } = useI18n();
  const id = useId();
  const [open, setOpen] = useState(false);
  return <div className="scene-music">
    <button type="button" className="sek scene-toggle" aria-expanded={open} aria-controls={id} onClick={() => setOpen(!open)}>
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" aria-hidden="true">
        <path d="M12 19H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v3M2 16l5-5 4 4 3-3" />
        <circle cx="11" cy="8" r="1.3" /><circle cx="17" cy="18" r="3" /><path d="M20 18V8l3 2" />
      </svg>
      {t("vision_model")}
    </button>
    <div id={id}>{open && <ScenePanel {...props} />}</div>
  </div>;
}

function ScenePanel(props: Props) {
  const { t } = useI18n();
  const catalog = useQuery({ queryKey: ["models", "catalog"], queryFn: backend.modelCatalog, networkMode: "always", retry: false });
  if (catalog.isPending) return <p role="status">{t("desktop_checking")}</p>;
  if (catalog.error) return <p role="alert">{modelErrorText(catalog.error, t)}</p>;
  const model = catalog.data.vision_model;
  if (!model) return <p role="alert">{t("vision_runtime_missing")}</p>;
  if (!model.enabled || !model.runtime_available) return <VisionModelCard catalog={catalog.data} disabled={props.disabled} />;
  return <FramePicker {...props} />;
}

interface Frame { id: number; jpeg: string }

function FramePicker({ duration, disabled, onApply }: Props) {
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
  return <div className="scene-picker">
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
