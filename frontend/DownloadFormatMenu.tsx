import { useId, type ReactNode } from "react";
import { audioFormats, type AudioFormat } from "./audio-formats";
import { PopupMenu, PopupMenuItem } from "./PopupMenu";
import "./download-format.css";

const metadataDescriptions = {
  en: {
    tagged: "Includes recorded model and usage metadata",
    aac: "Model and usage metadata unavailable in AAC",
    original: "Keeps existing file tags. Some originals lack model metadata.",
  },
  de: {
    tagged: "Enthält gespeicherte Angaben zu Modell und Nutzung",
    aac: "Keine Modell- und Nutzungshinweise in AAC",
    original: "Behält vorhandene Tags. Manche Originaldateien enthalten keine Modellangaben.",
  },
};

interface DownloadOption { label: string; hint: string; onChoose: () => void }

export function DownloadFormatMenu({ formats, label, menuLabel, originalLabel, language, title, descriptionId, className, disabled, onChoose, extra, children }: {
  formats: AudioFormat[];
  label: string;
  menuLabel: string;
  originalLabel: string;
  language: string;
  title?: string;
  descriptionId?: string;
  className: string;
  disabled?: boolean;
  onChoose: (format: AudioFormat) => void;
  extra?: DownloadOption;
  children: ReactNode;
}) {
  const id = useId();
  const metadata = metadataDescriptions[language === "de" ? "de" : "en"];
  const options = formats.map(format => ({
    label: audioFormats[format].label ?? originalLabel,
    hint: format === "aac" || format === "original" ? metadata[format] : metadata.tagged,
    onChoose: () => onChoose(format),
  }));
  if (extra) options.push(extra);
  return <PopupMenu label={label} menuLabel={menuLabel} title={title} descriptionId={descriptionId} disabled={disabled}
    className={`${className} download-format-trigger`} menuClassName="download-format-menu" triggerContent={children}>
    {close => options.map((option, index) => {
      const hintId = `${id}-${index}`;
      return <PopupMenuItem key={option.label} close={close} onChoose={option.onChoose} aria-label={option.label} aria-describedby={hintId}>
        {option.label}<span id={hintId} className="download-format-metadata">{option.hint}</span>
      </PopupMenuItem>;
    })}
  </PopupMenu>;
}
