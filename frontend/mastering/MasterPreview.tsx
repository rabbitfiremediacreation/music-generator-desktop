import { useEffect, useRef, useState } from "react";
import { backend } from "../backend";
import { decodePairs, startLoop, type Loop, type Mode } from "../react/audio/ab-loop";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { MasterChoice } from "./MasterChoice";
import type { MasterOptions } from "./types";

/** Hear the loudest passage with the current settings, switchable against the original at the same loudness. */
export function MasterPreview({ song, options, disabled }: { song: string; options: MasterOptions; disabled: boolean }) {
  const { t } = useI18n();
  const context = useRef<AudioContext>(null), loop = useRef<Loop>(null), request = useRef(0);
  const [mode, setMode] = useState<Mode>("after");
  const [phase, setPhase] = useState<"idle" | "loading" | "playing">("idle");
  const [error, setError] = useState<unknown>(null);
  const wanted = JSON.stringify(options);
  useEffect(() => () => stop(), [wanted]);
  useEffect(() => () => void context.current?.close().catch(() => {}), []);

  function stop() {
    request.current++;
    loop.current?.stop();
    loop.current = null;
    setPhase("idle");
  }

  async function play() {
    const current = ++request.current;
    setPhase("loading");
    setError(null);
    try {
      context.current ??= new AudioContext();
      const [, bytes] = await Promise.all([context.current.resume(), backend.previewMaster(song, options)]);
      if (current !== request.current) return;
      const rate = new DataView(bytes).getUint32(0, true);
      const buffers = decodePairs(context.current, bytes.slice(4), rate);
      if (!buffers) throw new Error("master_preview_failed");
      loop.current = startLoop(context.current, buffers, mode);
      setPhase("playing");
    } catch (cause) {
      if (current !== request.current) return;
      setError(cause);
      setPhase("idle");
    }
  }

  function select(next: Mode) {
    setMode(next);
    loop.current?.select(next);
  }

  return <div className="master-preview">
    <div className="master-result-listen">
      <button type="button" className="sek" disabled={disabled || phase === "loading"} onClick={phase === "playing" ? stop : () => void play()}>
        {t(phase === "playing" ? "master_preview_stop" : phase === "loading" ? "master_preview_loading" : "master_preview")}
      </button>
      <MasterChoice layout="compact" legend={t("master_version")} value={mode}
        options={[{ value: "before", label: t("master_original") }, { value: "after", label: t("master_master") }]} onChange={select} />
    </div>
    <p className="small">{t("master_preview_hint")}</p>
    {error != null && <ErrorState error={error} />}
  </div>;
}
