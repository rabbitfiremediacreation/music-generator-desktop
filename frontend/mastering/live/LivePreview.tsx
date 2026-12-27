import { useEffect, useEffectEvent, useRef, useState, type RefObject } from "react";
import { useI18n } from "../../react/i18n";
import { ErrorState } from "../../react/ui";
import type { Song } from "../../types";
import type { Deck } from "../deck";
import { MasterChoice } from "../MasterChoice";
import type { OutputLevel, PreviewOutput } from "../output-level";
import type { MasterOptions, MasterTreatment } from "../types";
import { LiveSession } from "./session";
import type { InsertRoute } from "./bridge";
import type { Recordings } from "./types";

interface Props {
  song: Song; deck: Deck; options: MasterOptions; proposal?: MasterTreatment; separable: boolean;
  output: RefObject<PreviewOutput>; onPeaks: (peaks: number[]) => void;
  route?: InsertRoute;
  matchLoudness: boolean; onMatch: (enabled: boolean) => void;
}

/** One local A/B choice for the song and its loop. Neither touches the library's export choice. */
export function LivePreview({ song, deck, options, proposal, separable, output, onPeaks, route, matchLoudness, onMatch }: Props) {
  const { t } = useI18n();
  const [side, setSide] = useState<"master" | "original">("master");
  const [info, setInfo] = useState<Recordings>();
  const [looping, setLooping] = useState(deck.looping);
  const [error, setError] = useState<unknown>(null);
  const session = useRef<LiveSession>(null);
  const open = useEffectEvent((live: LiveSession) => live.open(song, separable));
  const update = useEffectEvent((live: LiveSession) => live.update({ options, proposal, original: side === "original", matchLoudness }));
  useEffect(() => {
    let level: OutputLevel | null = null;
    const reset = () => { level = null; onPeaks([]); };
    const loop = () => setLooping(deck.looping);
    const live = new LiveSession(deck, {
      meters: snapshot => {
        level = snapshot.level;
        onPeaks(snapshot.peaks);
      },
      ready: loaded => {
        output.current = () => level;
        setInfo(loaded);
      },
      error: cause => { reset(); setError(cause); },
    });
    session.current = live;
    deck.addEventListener("pause", reset);
    deck.addEventListener("loopchange", loop);
    update(live);
    void open(live);
    return () => {
      deck.removeEventListener("pause", reset);
      deck.removeEventListener("loopchange", loop);
      live.close();
      session.current = null;
      output.current = null;
      reset();
    };
  }, [deck, separable, song.id, song.file, onPeaks, output]);
  useEffect(() => {
    session.current?.setInsert(route);
  }, [deck, separable, song.id, song.file, onPeaks, output, route]);
  useEffect(() => {
    if (session.current) update(session.current);
  }, [side, options, proposal, matchLoudness]);

  const passage = () => {
    if (deck.looping) deck.stopPassage();
    else if (info) void deck.playPassage(info.start, info.seconds).catch(cause => {
      deck.stopPassage();
      setError(cause);
    });
  };
  /** Play the last seconds up to the end. The song stops there, so a hard ending can be heard. */
  const ending = () => {
    if (!info) return;
    deck.stopPassage();
    deck.currentTime = Math.max(0, Math.ceil(info.end) - info.seconds);
    void deck.play().catch(setError);
  };
  return <>
    <div className="master-result-listen">
      {info && options.tracks && (!proposal || !Object.keys(info.tracks).length) &&
        <span className="small">{t("master_basis_stereo")}</span>}
      <button type="button" className="sek" disabled={!info || !!error} onClick={passage} aria-pressed={looping}>
        {t(looping ? "master_preview_stop" : !info && !error ? "master_preview_loading" : "master_preview")}
      </button>
      <button type="button" className="sek" disabled={!info || !!error} onClick={ending}>{t("master_preview_end")}</button>
      <MasterChoice layout="compact" legend={t("master_version")} value={side} disabled={!!error}
        options={[{ value: "original", label: t("master_original") }, { value: "master", label: t("master_master") }]}
        onChange={setSide} />
      <button type="button" className="sek master-match" disabled={!!error} aria-pressed={matchLoudness}
        title={t("master_match_hint")} onClick={() => onMatch(!matchLoudness)}>{t("master_match")}</button>
    </div>
    {error != null && <ErrorState error={error} />}
  </>;
}
