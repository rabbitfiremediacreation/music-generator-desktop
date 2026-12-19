import { useI18n } from "../react/i18n";
import { audioTime } from "../song-result";
import type { Song } from "../types";
import { sectionName, sectionText } from "./section-messages";
import { useFlashSections } from "./sections";
import "./sections.css";

/** Offer the starts of the sections as positions for a new ending. */
export function FlashSectionChoice({ song, onChoose }: { song: Song; onChoose: (seconds: number) => void }) {
  const text = sectionText(useI18n().language);
  const starts = useFlashSections(song).filter(section => section.start >= 1);
  if (!starts.length) return null;
  return <div className="flash-section-choice" role="group" aria-label={text.retake}>
    <span className="small">{text.retake}</span>
    {starts.map(section => <button key={section.start} type="button" className="sek mini" onClick={() => onChoose(section.start)}>
      {sectionName(section.name, text)} · {audioTime(section.start)}</button>)}
  </div>;
}
