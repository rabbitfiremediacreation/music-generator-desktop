import { useEffect, useEffectEvent, useState } from "react";
import { flushSync } from "react-dom";
import { useI18n } from "../react/i18n";
import { usePlayer } from "../react/player";
import { audioTime } from "../song-result";
import type { Song } from "../types";
import { sectionName, sectionText } from "./section-messages";
import { useFlashSections } from "./sections";
import type { FlashSection } from "./types";
import "./sections.css";

/** Sections below the waveform of the loaded song: jump to one, or repeat the current one. The player keeps the loop while it reloads the song. */
export function FlashSections() {
  const { song } = usePlayer();
  return song && <SongSections key={song.id} song={song} />;
}

function SongSections({ song }: { song: Song }) {
  const sections = useFlashSections(song);
  return sections.length > 0 && <SectionTimeline sections={sections} />;
}

function SectionTimeline({ sections }: { sections: FlashSection[] }) {
  const { engine, playing, loop, setLoop, setError } = usePlayer(), { language } = useI18n(), text = sectionText(language);
  const [time, setTime] = useState(0), looped = sections.find(section => section.start === loop?.[0]);
  const repeatSection = ({ start, end }: FlashSection) => setLoop([start, end]);
  const current = sections.filter(section => section.start <= time).at(-1) ?? sections[0];
  const duration = sections[sections.length - 1].end;
  const play = (section: FlashSection) => void engine.current?.play(section.start).catch(cause => setError(String(cause)));
  const advance = useEffectEvent(() => {
    const now = engine.current?.getCurrentTime() ?? 0;
    if (playing && looped && now >= looped.end) play(looped);
    else setTime(now);
  });
  const repeat = useEffectEvent(() => { if (looped) play(looped); });
  useEffect(() => {
    advance();
    const offs = [engine.current?.on("timeupdate", () => advance()), engine.current?.on("finish", () => repeat())];
    return () => offs.forEach(off => off?.());
  }, [engine]);
  /** The engine reports the new time while it jumps, so the loop has to move first. */
  const jump = (section: FlashSection) => {
    if (looped) flushSync(() => repeatSection(section));
    play(section);
  };
  return <div className="flash-sections" role="group" aria-label={text.sections}>
    <div className="flash-section-strip">
      {sections.map(section => {
        const name = sectionName(section.name, text), label = text.jump(name, audioTime(section.start));
        return <button key={section.start} type="button" data-section={section.name} aria-label={label} title={label} aria-current={section === current || undefined}
          style={{ left: `${section.start / duration * 100}%`, width: `${(section.end - section.start) / duration * 100}%` }}
          onClick={() => jump(section)}>{name}</button>;
      })}
    </div>
    <div className="flash-section-status">
      <button type="button" aria-pressed={looped !== undefined} onClick={() => looped ? setLoop(undefined) : repeatSection(current)}>↻ {text.loop}</button>
      <span>{sectionName((looped ?? current).name, text)}</span>
      <span className="flash-section-note" title={text.approximate_hint}>{text.approximate}</span>
    </div>
  </div>;
}
